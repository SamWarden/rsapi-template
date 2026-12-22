use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, header},
};
use envconfig::Envconfig;
use libtest_mimic::Trial;
use migration::{Migrator, MigratorTrait};
use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
use serde_json::{Value, json};
use std::{env, sync::Arc};
use tokio::runtime::Handle;
use tower::ServiceExt;
use url::Url;
use user_service::{
    di,
    infra::jwt_manager::{HmacJwtManager, JwtConfig},
    presentation::api,
};
use uuid::Uuid;

pub struct Fixture {
    url: Url,
    admin: DatabaseConnection,
    template: String,
}

impl Fixture {
    pub async fn new() -> Arc<Self> {
        let url: Url = env::var("TEST_DATABASE_URL")
            .expect("Set TEST_DATABASE_URL or run just test")
            .parse()
            .unwrap();
        let admin = Database::connect(url.as_str()).await.unwrap();
        let version: String = admin
            .query_one_raw(sea_orm::raw_sql!(Postgres, "SHOW server_version_num"))
            .await
            .unwrap()
            .unwrap()
            .try_get_by_index(0)
            .unwrap();
        assert_eq!(
            version.parse::<u32>().unwrap() / 10000,
            18,
            "PostgreSQL 18 required"
        );
        let template = format!("template_{}", Uuid::new_v4().simple());
        let fixture = Arc::new(Self {
            url,
            admin,
            template,
        });
        let db = fixture.create(&fixture.template, "template0").await;
        Migrator::up(&db, None).await.unwrap();
        db.close().await.unwrap();
        fixture
    }

    async fn create(&self, name: &str, source: &str) -> DatabaseConnection {
        self.admin
            .execute_unprepared(&format!("CREATE DATABASE {name} TEMPLATE {source}"))
            .await
            .unwrap();
        let mut url = self.url.clone();
        url.set_path(name);
        Database::connect(url.as_str()).await.unwrap()
    }

    async fn drop_db(&self, name: &str) {
        self.admin
            .execute_unprepared(&format!("DROP DATABASE {name} WITH (FORCE)"))
            .await
            .unwrap();
    }

    pub async fn finish(&self) {
        self.drop_db(&self.template).await;
        self.admin.close_by_ref().await.unwrap();
    }

    pub fn case<F, Fut>(self: &Arc<Self>, name: &str, test: F) -> Trial
    where
        F: FnOnce(Client) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let fixture = self.clone();
        let runtime = Handle::current();
        Trial::test(name, move || {
            runtime.block_on(async move {
                let name = format!("case_{}", Uuid::new_v4().simple());
                let db = fixture.create(&name, &fixture.template).await;
                let vars = [
                    ("JWT_SECRET".into(), Uuid::new_v4().to_string()),
                    ("JWT_ACCESS_TTL".into(), "1h 30m".into()),
                    ("JWT_REFRESH_TTL".into(), "24h".into()),
                ]
                .into();
                let http = api::HttpConfig::init_from_hashmap(&vars).unwrap();
                let jwt =
                    HmacJwtManager::new(JwtConfig::init_from_hashmap(&vars).unwrap()).unwrap();
                let container = di::init(db.clone(), http, jwt).await.unwrap();
                let client = Client {
                    router: api::router(container.clone()),
                };
                // Await the test task before propagating a panic so cleanup still runs.
                let result = tokio::spawn(test(client)).await;
                container.close().await;
                db.close().await.unwrap();
                fixture.drop_db(&name).await;
                if let Err(err) = result {
                    std::panic::resume_unwind(err.into_panic());
                }
                Ok(())
            })
        })
    }
}

pub struct Client {
    router: Router,
}
pub struct Reply {
    pub status: u16,
    pub body: Value,
    pub cookies: Vec<String>,
}

impl Reply {
    pub fn expect(self, status: u16) -> Self {
        assert_eq!(self.status, status, "{}", self.body);
        self
    }
    pub fn cookie(&self, name: &str) -> &str {
        self.cookies
            .iter()
            .find(|line| line.starts_with(&format!("{name}=")))
            .unwrap()
            .split(';')
            .next()
            .unwrap()
    }
    pub fn access(&self) -> &str {
        self.cookie("access_token")
    }
    pub fn refresh(&self) -> &str {
        self.cookie("refresh_token")
    }
    pub fn id(&self) -> &str {
        self.body["user_id"].as_str().unwrap()
    }
}

pub fn registration(username: &str) -> Value {
    json!({"email":format!("{username}@example.org"),"password":"secret-pass","username":username,
        "first_name":"Ada","last_name":"Lovelace"})
}

impl Client {
    pub async fn send(&self, method: &str, path: &str, cookie: &str, body: Value) -> Reply {
        let uri = if path.starts_with("/auth")
            || path.starts_with("/users")
            || path.starts_with("/admins")
        {
            format!("/api/v1{path}")
        } else {
            path.to_string()
        };
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, cookie)
            .body(if body.is_null() {
                Body::empty()
            } else {
                Body::from(body.to_string())
            })
            .unwrap();
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let cookies = response
            .headers()
            .get_all(header::SET_COOKIE)
            .iter()
            .map(|h| h.to_str().unwrap().to_string())
            .collect();
        let bytes = to_bytes(response.into_body(), 1_000_000).await.unwrap();
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        };
        Reply {
            status,
            body,
            cookies,
        }
    }
    pub async fn get(&self, path: &str, cookie: &str) -> Reply {
        self.send("GET", path, cookie, Value::Null).await
    }
    pub async fn post(&self, path: &str, cookie: &str, body: Value) -> Reply {
        self.send("POST", path, cookie, body).await
    }
    pub async fn signup(&self, user: &str) -> Reply {
        self.post("/auth/email/signup", "", registration(user))
            .await
            .expect(201)
    }
    pub async fn login(&self, user: &str) -> Reply {
        self.post(
            "/auth/email/login",
            "",
            json!({"email":format!("{user}@example.org"),"password":"secret-pass"}),
        )
        .await
    }
    pub async fn admin(&self) -> Reply {
        self.post("/admins/initialize", "", registration("admin"))
            .await
            .expect(201);
        self.login("admin").await.expect(200)
    }
}
