mod common;
use common::{Client, Fixture, registration};
use froodi::async_impl::Container;
use libtest_mimic::Arguments;
use sea_orm::{ConnectionTrait, DatabaseConnection, DbBackend, DbErr, raw_sql};
use serde_json::{Value, json};
use user_service::{
    domain::{admin::AdminService, errors::Error, user::NewUser},
    infra::db::{
        ReadConnection, SeaOrmAdminReader, SeaOrmUserReader, TransactionalConnection, Users,
        tx_manager::SeaOrmTxManager,
    },
    interface::{
        reader::{admin::AdminReader, user::UserReader},
        repo::user::UserRepo,
        tx_manager::TxManager,
    },
};
use uuid::Uuid;

fn main() {
    let args = Arguments::from_args();
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let fixture = runtime.block_on(Fixture::new());
    let cases = {
        let _entered = runtime.enter();
        vec![
            fixture.case("signup_login_and_profile", signup_login_and_profile),
            fixture.case("registration_validation", registration_validation),
            fixture.case("unique_profiles", unique_profiles),
            fixture.case("initialize_once", initialize_once),
            fixture.container_case(
                "existing_admin_blocks_creation",
                existing_admin_blocks_creation,
            ),
            fixture.case("initialization_conflict", initialization_conflict),
            fixture.case("rotation_and_logout", rotation_and_logout),
            fixture.container_case("expired_session", expired_session),
            fixture.case("request_identity", request_identity),
            fixture.case("access_control", access_control),
            fixture.container_case("admin_membership_changes", admin_membership_changes),
            fixture.case("admin_user_lifecycle", admin_user_lifecycle),
            fixture.case("filtered_lists", filtered_lists),
            fixture.case("health_and_contract", health_and_contract),
            fixture.container_case("session_connections", session_connections),
            fixture.container_case("request_transactions", request_transactions),
            fixture.container_case("failed_admin_insert", failed_admin_insert),
            fixture.container_case("cancelled_transaction", cancelled_transaction),
        ]
    };
    let result = libtest_mimic::run(&args, cases);
    runtime.block_on(fixture.finish());
    result.exit();
}

async fn signup_login_and_profile(c: Client) {
    let user = c.signup("Alice_5").await;
    assert_eq!(user.body.as_object().unwrap().len(), 2);
    for key in ["user_id", "session_id"] {
        Uuid::parse_str(user.body[key].as_str().unwrap()).unwrap();
    }
    let login = c.login("alice_5").await.expect(200);
    assert_eq!(login.id(), user.id());
    assert_ne!(login.body["session_id"], user.body["session_id"]);
    for response in [&user, &login] {
        assert_eq!(response.cookies.len(), 2);
        for line in &response.cookies {
            for attr in ["HttpOnly", "Secure", "SameSite=Lax"] {
                assert!(line.contains(attr));
            }
            let (path, age) = if line.starts_with("refresh_token=") {
                ("Path=/api/v1/auth/refresh", "Max-Age=86400")
            } else {
                ("Path=/", "Max-Age=5400")
            };
            assert!(line.split("; ").any(|a| a == path));
            assert!(line.split("; ").any(|a| a == age));
        }
    }
    let profile = c.get("/users/me", login.access()).await.expect(200).body;
    assert_eq!(profile.as_object().unwrap().len(), 8);
    assert_eq!(profile["email"], "Alice_5@example.org");
    assert_eq!(profile["username"], "Alice_5");
    assert_eq!(profile["status"], "active");
    assert_eq!(profile["id"], user.id());
    c.post(
        "/auth/email/login",
        "",
        json!({"email":"alice_5@example.org","password":"wrong"}),
    )
    .await
    .expect(401);
    let updated = c
        .send(
            "PUT",
            "/users/me",
            login.access(),
            json!({"first_name":" Ann ","username":"Alice_5"}),
        )
        .await
        .expect(200);
    assert!(updated.body["last_name"].is_null());
    assert_eq!(updated.body["first_name"], "Ann");
    let renamed = c
        .send(
            "PUT",
            "/users/me",
            login.access(),
            json!({"last_name":"Byron"}),
        )
        .await
        .expect(200);
    assert_eq!(renamed.body["last_name"], "Byron");
    c.send(
        "PUT",
        "/users/me",
        login.access(),
        json!({"last_name":null}),
    )
    .await
    .expect(200);
    assert!(c.get("/users/me", user.access()).await.expect(200).body["last_name"].is_null());
}

async fn registration_validation(c: Client) {
    for (field, value) in [
        ("email", "invalid"),
        ("username", "abc!d"),
        ("username", "abcd"),
        ("first_name", " "),
        ("password", "short"),
    ] {
        let mut body = registration("alice");
        body[field] = json!(value);
        c.post("/auth/email/signup", "", body).await.expect(422);
    }
    let mut body = registration("alice");
    body.as_object_mut().unwrap().remove("first_name");
    c.post("/admins/initialize", "", body).await.expect(422);
    let mut body = registration("alice");
    body["last_name"] = Value::Null;
    c.post("/auth/email/signup", "", body).await.expect(201);
}

async fn unique_profiles(c: Client) {
    let alice = c.signup("alice").await;
    let bob = c.signup("bobby").await;
    let mut duplicate = registration("carol");
    duplicate["username"] = json!("alice");
    assert_eq!(
        c.post("/auth/email/signup", "", duplicate)
            .await
            .expect(409)
            .body["code"],
        "USERNAME_ALREADY_EXISTS"
    );
    duplicate = registration("carol");
    duplicate["email"] = json!("ALICE@Example.ORG");
    assert_eq!(
        c.post("/auth/email/signup", "", duplicate)
            .await
            .expect(409)
            .body["code"],
        "EMAIL_ALREADY_EXISTS"
    );
    c.send(
        "PUT",
        "/users/me",
        bob.access(),
        json!({"username":"alice"}),
    )
    .await
    .expect(409);
    for invalid in [
        json!({"username":"no"}),
        json!({"username":null,"first_name":"Ada"}),
        json!({"first_name":null,"username":"other"}),
        json!({"status":"inactive"}),
        json!({"email":"other@example.org"}),
        json!({"last_name":"  "}),
    ] {
        c.send("PUT", "/users/me", alice.access(), invalid)
            .await
            .expect(422);
    }
    let (a, b) = tokio::join!(
        c.send(
            "PUT",
            "/users/me",
            alice.access(),
            json!({"username":"carol"})
        ),
        c.send(
            "PUT",
            "/users/me",
            bob.access(),
            json!({"username":"carol"})
        )
    );
    let mut statuses = [a.status, b.status];
    statuses.sort();
    assert_eq!(statuses, [200, 409]);
}

async fn initialize_once(c: Client) {
    assert_eq!(
        c.get("/admins/initialized", "").await.expect(200).body,
        json!({"initialized":false})
    );
    let (a, b) = tokio::join!(
        c.post("/admins/initialize", "", registration("admin")),
        c.post("/admins/initialize", "", registration("other"))
    );
    let (created, conflict) = if a.status == 201 { (a, b) } else { (b, a) };
    assert_eq!(
        conflict.expect(409).body["code"],
        "ADMIN_ALREADY_INITIALIZED"
    );
    assert_eq!(created.status, 201);
    assert!(created.cookies.is_empty());
    assert_eq!(created.body.as_object().unwrap().len(), 1);
    Uuid::parse_str(created.id()).unwrap();
    assert_eq!(
        c.get("/admins/initialized", "").await.expect(200).body,
        json!({"initialized":true})
    );
}

async fn existing_admin_blocks_creation(app: Container) {
    let request = app.enter_build().unwrap();
    let tx = request.get::<SeaOrmTxManager>().await.unwrap();
    let admins = request.get::<AdminService>().await.unwrap();
    let users = request.get::<Users>().await.unwrap();

    tx.begin().await.unwrap();
    admins.initialize(new_admin()).await.unwrap();
    tx.commit().await.unwrap();

    let candidate = NewUser {
        username: "second".into(),
        email: "second@example.org".into(),
        ..new_admin()
    };
    tx.begin().await.unwrap();
    assert!(matches!(
        admins.initialize(candidate).await,
        Err(Error::Initialized)
    ));
    // Check before rollback so it cannot hide an unintended user insert.
    assert!(!users.username_exists("second").await.unwrap());
    tx.rollback().await.unwrap();
    request.close().await;
}

async fn initialization_conflict(c: Client) {
    let user = c.signup("Alice").await;
    let mut existing = registration("admin");
    existing["email"] = json!("alice@example.org");
    c.post("/admins/initialize", "", existing).await.expect(409);
    c.get("/admins", user.access()).await.expect(403);
    assert_eq!(
        c.get("/admins/initialized", "").await.expect(200).body,
        json!({"initialized":false})
    );
    let admin = c.admin().await;
    let page = c.get("/admins", admin.access()).await.expect(200).body;
    assert_eq!(page["pagination"]["total"], 1);
    assert_eq!(page["data"][0]["id"], admin.id());
}

async fn rotation_and_logout(c: Client) {
    let user = c.signup("alice").await;
    let second = c.login("alice").await.expect(200);
    let refresh_as_access = user.refresh().replace("refresh_token=", "access_token=");
    c.get("/users/me", &refresh_as_access).await.expect(401);
    c.post("/auth/logout", &refresh_as_access, Value::Null)
        .await
        .expect(401);
    c.post(
        "/auth/refresh",
        &user.access().replace("access_token=", "refresh_token="),
        Value::Null,
    )
    .await
    .expect(401);
    let (a, b) = tokio::join!(
        c.post("/auth/refresh", user.refresh(), Value::Null),
        c.post("/auth/refresh", user.refresh(), Value::Null)
    );
    let (rotated, rejected) = if a.status == 200 { (a, b) } else { (b, a) };
    rejected.expect(401);
    assert_eq!(rotated.status, 200);
    assert_eq!(rotated.body, user.body);
    assert_ne!(rotated.refresh(), user.refresh());
    assert_ne!(rotated.access(), user.access());
    c.get("/users/me", rotated.access()).await.expect(200);
    let logout = c
        .post("/auth/logout", rotated.access(), Value::Null)
        .await
        .expect(204);
    assert_eq!(logout.cookies.len(), 2);
    assert!(logout.cookies.iter().all(|v| v.contains("Max-Age=0")));
    c.get("/users/me", user.access()).await.expect(401);
    c.post("/auth/refresh", rotated.refresh(), Value::Null)
        .await
        .expect(401);
    c.get("/users/me", second.access()).await.expect(200);
}

async fn expired_session(app: Container) {
    use sea_orm::sea_query::{Expr, Query};

    let db = app.get::<DatabaseConnection>().await.unwrap();
    let client = Client::new(app);
    let user = client.signup("alice").await;
    // Expire the database session while both signed tokens are still valid.
    let expire = Query::update()
        .table("sessions")
        .value("expires_at", Expr::current_timestamp())
        .to_owned();
    assert_eq!(db.execute(&expire).await.unwrap().rows_affected(), 1);
    client.get("/users/me", user.access()).await.expect(401);
    client
        .post("/auth/refresh", user.refresh(), Value::Null)
        .await
        .expect(401);
}

async fn request_identity(c: Client) {
    let alice = c.signup("alice").await;
    let bob = c.signup("bobby").await;
    let cookies = format!("theme=dark; {}; {}", alice.access(), bob.refresh());
    let (a, b, anonymous) = tokio::join!(
        c.get("/users/me", &cookies),
        c.get("/users/me", bob.access()),
        c.get("/users/me", alice.refresh()),
    );
    assert_eq!(a.expect(200).body["id"], alice.id());
    assert_eq!(b.expect(200).body["id"], bob.id());
    anonymous.expect(401);
    c.get("/users/me", "access_token=invalid").await.expect(401);
    c.post("/auth/logout", "", Value::Null).await.expect(204);
    c.post("/auth/logout", "access_token=invalid", Value::Null)
        .await
        .expect(401);
    c.post("/auth/logout", alice.access(), Value::Null)
        .await
        .expect(204);
    c.post("/auth/logout", alice.access(), Value::Null)
        .await
        .expect(204);
    c.get("/users/me", bob.access()).await.expect(200);
}

async fn access_control(c: Client) {
    let user = c.signup("alice").await;
    c.get("/users/me", "").await.expect(401);
    c.post("/auth/refresh", "", Value::Null).await.expect(401);
    let path = format!("/users/{}", user.id());
    c.get(&path, "").await.expect(401);
    for uri in ["/users", "/admins", &path] {
        c.get(uri, user.access()).await.expect(403);
    }
    let update = json!({"first_name":"Alice"});
    for uri in ["/users/me", path.as_str()] {
        c.send("PUT", uri, "", update.clone()).await.expect(401);
    }
    let updated = c
        .send("PUT", &path, user.access(), update.clone())
        .await
        .expect(200);
    assert_eq!(updated.body["id"], user.id());
    assert_eq!(
        c.get("/users/me", user.access()).await.expect(200).body["first_name"],
        "Alice"
    );

    let other = c.signup("bobby").await;
    c.send("PUT", &path, other.access(), json!({"first_name":"Bob"}))
        .await
        .expect(403);
    for action in ["activate", "deactivate"] {
        let uri = format!("{path}/{action}");
        c.post(&uri, "", Value::Null).await.expect(401);
        c.post(&uri, user.access(), Value::Null).await.expect(403);
    }
    c.post("/auth/logout", user.access(), Value::Null)
        .await
        .expect(204);
    c.send("PUT", &path, user.access(), update)
        .await
        .expect(401);
}

async fn admin_membership_changes(app: Container) {
    use sea_orm::sea_query::{Expr, ExprTrait, Query};

    let db = app.get::<DatabaseConnection>().await.unwrap();
    let client = Client::new(app);
    let user = client.signup("alice").await;
    let id = Uuid::parse_str(user.id()).unwrap();
    let access = user.access();
    client.get("/admins", access).await.expect(403);

    // Keep using the original cookie while the database membership changes.
    let grant = Query::insert()
        .into_table("admins")
        .columns(["user_id"])
        .values_panic([id.into()])
        .to_owned();
    db.execute(&grant).await.unwrap();
    client.get("/admins", access).await.expect(200);
    client.get("/users", access).await.expect(200);

    let revoke = Query::delete()
        .from_table("admins")
        .and_where(Expr::col("user_id").eq(id))
        .to_owned();
    db.execute(&revoke).await.unwrap();
    client.get("/admins", access).await.expect(403);
    client.get("/users", access).await.expect(403);
    client.get("/users/me", access).await.expect(200);
}

async fn admin_user_lifecycle(c: Client) {
    let admin = c.admin().await;
    let user = c.signup("alice").await;
    let second = c.login("alice").await.expect(200);
    let path = format!("/users/{}", user.id());
    let me = c.get("/users/me", admin.access()).await.expect(200);
    let by_id = c.get(&path, admin.access()).await.expect(200);
    assert_eq!(me.body["id"], admin.id());
    assert_eq!(by_id.body["id"], user.id());
    c.get("/users/bad-id", admin.access()).await.expect(400);
    c.get(&format!("/users/{}", Uuid::new_v4()), admin.access())
        .await
        .expect(404);
    c.send("PUT", &path, admin.access(), json!({"username":"admin"}))
        .await
        .expect(409);
    c.send(
        "PUT",
        &path,
        admin.access(),
        json!({"email":"other@example.org"}),
    )
    .await
    .expect(422);
    c.send(
        "PUT",
        &path,
        admin.access(),
        json!({"username":"user_2","last_name":"Lee"}),
    )
    .await
    .expect(200);
    let profile = c.get(&path, admin.access()).await.expect(200).body;
    assert_eq!(profile["username"], "user_2");
    assert_eq!(profile["last_name"], "Lee");
    c.send("PUT", &path, admin.access(), json!({"last_name":null}))
        .await
        .expect(200);
    assert!(c.get(&path, admin.access()).await.expect(200).body["last_name"].is_null());
    c.post(
        &format!("/users/{}/deactivate", admin.id()),
        admin.access(),
        Value::Null,
    )
    .await
    .expect(403);
    c.post(&format!("{path}/activate"), admin.access(), Value::Null)
        .await
        .expect(204);
    c.get("/users/me", user.access()).await.expect(200);

    c.post(&format!("{path}/deactivate"), admin.access(), Value::Null)
        .await
        .expect(204);
    c.login("alice").await.expect(403);
    for session in [&user, &second] {
        c.get("/users/me", session.access()).await.expect(401);
    }
    c.post(&format!("{path}/activate"), admin.access(), Value::Null)
        .await
        .expect(204);
    c.post("/auth/refresh", user.refresh(), Value::Null)
        .await
        .expect(401);
    c.get("/users/me", second.access()).await.expect(401);
    c.login("alice").await.expect(200);
}

async fn filtered_lists(c: Client) {
    let admin = c.admin().await;
    let user = c.signup("alice").await;
    c.signup("bobby").await;
    c.post(
        &format!("/users/{}/deactivate", user.id()),
        admin.access(),
        Value::Null,
    )
    .await
    .expect(204);
    let filters = format!(
        "user_id={}&user_id={}&status=active&status=inactive&limit=1&order_by=desc&sort_by=username",
        user.id(),
        admin.id()
    );
    for (route, id, status, total) in [
        ("/users", user.id(), "inactive", 2),
        ("/admins", admin.id(), "active", 1),
    ] {
        let page = c
            .get(&format!("{route}?{filters}"), admin.access())
            .await
            .expect(200)
            .body;
        assert_eq!(page["data"][0]["id"], id);
        assert_eq!(page["data"][0]["status"], status);
        assert!(page["data"][0].get("password_hash").is_none());
        assert_eq!(page["data"].as_array().unwrap().len(), 1);
        assert_eq!(
            page["pagination"],
            json!({"offset":0,"limit":1,"total":total})
        );
    }
    let page = c
        .get(&format!("/users?{filters}&offset=1"), admin.access())
        .await
        .expect(200)
        .body;
    assert_eq!(page["data"][0]["id"], admin.id());
    assert_eq!(
        c.get("/admins?status=inactive", admin.access())
            .await
            .expect(200)
            .body["data"],
        json!([])
    );
    for q in [
        "limit=0",
        "limit=101",
        "order_by=bad",
        "status=unknown",
        "user_id=bad",
        "sort_by=password",
    ] {
        for route in ["/users", "/admins"] {
            c.get(&format!("{route}?{q}"), admin.access())
                .await
                .expect(400);
        }
    }
}

async fn health_and_contract(c: Client) {
    for path in ["/health", "/ready"] {
        c.get(path, "").await.expect(200);
    }
    let spec = c.get("/api-docs/openapi.json", "").await.expect(200).body;
    assert_eq!(
        spec["paths"]
            .as_object()
            .unwrap()
            .values()
            .map(|p| p.as_object().unwrap().len())
            .sum::<usize>(),
        16
    );
    fn validate(node: &Value, root: &Value) {
        match node {
            Value::Object(map) => {
                if let Some(reference) = map.get("$ref") {
                    let path = reference.as_str().unwrap().strip_prefix('#').unwrap();
                    assert!(root.pointer(path).is_some(), "Missing {path}");
                }
                for v in map.values() {
                    validate(v, root);
                }
            }
            Value::Array(list) => {
                for v in list {
                    validate(v, root);
                }
            }
            _ => {}
        }
    }
    validate(&spec, &spec);
}

fn new_admin() -> NewUser {
    NewUser {
        email: "admin@example.org".into(),
        username: "admin".into(),
        first_name: "Ada".into(),
        last_name: None,
        password_hash: "test-hash".into(),
    }
}

async fn session_connections(app: Container) {
    let request = app.enter_build().unwrap();
    let tx = request.get::<SeaOrmTxManager>().await.unwrap();
    let db = request.get::<TransactionalConnection>().await.unwrap();
    let reader = request.get::<ReadConnection>().await.unwrap();
    let select = raw_sql!(Postgres, "SELECT 1");

    assert_eq!(db.get_database_backend(), DbBackend::Postgres);
    assert_eq!(reader.query_all_raw(select.clone()).await.unwrap().len(), 1);
    assert!(matches!(
        db.execute_raw(select.clone()).await,
        Err(DbErr::Custom(_))
    ));
    assert!(matches!(
        db.execute_unprepared("SELECT 1").await,
        Err(DbErr::Custom(_))
    ));
    assert!(matches!(
        db.query_one_raw(select.clone()).await,
        Err(DbErr::Custom(_))
    ));
    assert!(matches!(
        db.query_all_raw(select.clone()).await,
        Err(DbErr::Custom(_))
    ));

    tx.begin().await.unwrap();
    // Only the connection that created the temporary table can see it.
    db.execute_unprepared("CREATE TEMP TABLE pending (id int) ON COMMIT DROP")
        .await
        .unwrap();
    db.execute_raw(raw_sql!(Postgres, "INSERT INTO pending VALUES (1), (2)"))
        .await
        .unwrap();
    let pending = raw_sql!(Postgres, "SELECT id FROM pending");
    assert_eq!(db.query_all_raw(pending.clone()).await.unwrap().len(), 2);
    assert_eq!(reader.query_all_raw(pending).await.unwrap().len(), 2);
    tx.commit().await.unwrap();

    assert!(matches!(
        db.query_one_raw(select.clone()).await,
        Err(DbErr::Custom(_))
    ));
    assert!(reader.query_one_raw(select).await.unwrap().is_some());
    request.close().await;
}

async fn request_transactions(app: Container) {
    let first = app.clone().enter_build().unwrap();
    let second = app.enter_build().unwrap();
    let tx = first.get::<SeaOrmTxManager>().await.unwrap();
    let other_tx = second.get::<SeaOrmTxManager>().await.unwrap();
    let admins = first.get::<AdminService>().await.unwrap();
    let admin_reader = first.get::<SeaOrmAdminReader>().await.unwrap();
    let other_admin_reader = second.get::<SeaOrmAdminReader>().await.unwrap();
    let reader = first.get::<SeaOrmUserReader>().await.unwrap();
    let other = second.get::<SeaOrmUserReader>().await.unwrap();

    assert!(tx.commit().await.is_err());
    assert!(tx.rollback().await.is_err());
    assert!(!admin_reader.initialized().await.unwrap());

    tx.begin().await.unwrap();
    assert!(tx.begin().await.is_err());
    other_tx.begin().await.unwrap();
    let user = admins.initialize(new_admin()).await.unwrap();
    assert!(admin_reader.initialized().await.unwrap());
    assert_eq!(reader.get(user.id).await.unwrap().username, "admin");
    assert!(!other_admin_reader.initialized().await.unwrap());
    assert!(matches!(other.get(user.id).await, Err(Error::UserNotFound)));

    tx.rollback().await.unwrap();
    assert!(!admin_reader.initialized().await.unwrap());
    assert!(matches!(
        reader.get(user.id).await,
        Err(Error::UserNotFound)
    ));
    other_tx.commit().await.unwrap();

    tx.begin().await.unwrap();
    let user = admins.initialize(new_admin()).await.unwrap();
    tx.commit().await.unwrap();
    assert!(other_admin_reader.initialized().await.unwrap());
    assert_eq!(other.get(user.id).await.unwrap().username, "admin");

    // A write outside a transaction must never fall back to the pool.
    let mut changed = user;
    changed.first_name = "Changed".into();
    let users = first.get::<Users>().await.unwrap();
    assert!(users.update(&changed).await.is_err());
    assert_eq!(other.get(changed.id).await.unwrap().first_name, "Ada");
    first.close().await;
    second.close().await;
}

async fn cancelled_transaction(app: Container) {
    let request = app.clone().enter_build().unwrap();
    let (inserted, wait_for_insert) = tokio::sync::oneshot::channel();
    let task = tokio::spawn(async move {
        let tx = request.get::<SeaOrmTxManager>().await.unwrap();
        let admins = request.get::<AdminService>().await.unwrap();
        tx.begin().await.unwrap();
        let user = admins.initialize(new_admin()).await.unwrap();
        inserted.send(user.id).unwrap();
        std::future::pending::<()>().await;
    });
    let id = wait_for_insert.await.unwrap();
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());

    // Retrying the same registration also proves that the initialization lock was released.
    let next = app.enter_build().unwrap();
    let tx = next.get::<SeaOrmTxManager>().await.unwrap();
    let admins = next.get::<AdminService>().await.unwrap();
    let reader = next.get::<SeaOrmUserReader>().await.unwrap();
    tx.begin().await.unwrap();
    tokio::time::timeout(
        std::time::Duration::from_secs(5),
        admins.initialize(new_admin()),
    )
    .await
    .expect("cancelled request retained the admin lock")
    .unwrap();
    tx.commit().await.unwrap();
    assert!(matches!(reader.get(id).await, Err(Error::UserNotFound)));
    next.close().await;
}

async fn failed_admin_insert(app: Container) {
    let db = app.get::<DatabaseConnection>().await.unwrap();
    let client = Client::new(app);
    // Fail the second insert after the user has already been created.
    db.execute_unprepared("ALTER TABLE admins ADD CONSTRAINT reject_admin CHECK (false)")
        .await
        .unwrap();
    client
        .post("/admins/initialize", "", registration("admin"))
        .await
        .expect(500);

    db.execute_unprepared("ALTER TABLE admins DROP CONSTRAINT reject_admin")
        .await
        .unwrap();
    client
        .post("/admins/initialize", "", registration("admin"))
        .await
        .expect(201);
}
