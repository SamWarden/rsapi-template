use crate::fixtures::{DbRequest, Suite};
use froodi::async_impl::Container;
use sea_orm::{ConnectionTrait, DbBackend, DbErr, RuntimeErr, raw_sql};
use std::sync::Arc;
use user_service::{
    domain::{
        admin::Admin,
        errors::{Error, Result},
        user::NewUser,
    },
    infra::db::{ReadConnection, TransactionalConnection, tx_manager::SeaOrmTxManager},
    interface::{
        reader::{admin::AdminReader, user::UserReader},
        repo::user::UserRepo,
        tx_manager::TxManager,
    },
};

pub fn tests(suite: &mut Suite) {
    suite.container_test(
        "existing_admin_blocks_creation",
        existing_admin_blocks_creation,
    );
    suite.container_test(
        "username_constraint_returns_attempted_value",
        username_constraint_returns_attempted_value,
    );
    suite.container_test("writes_require_transaction", writes_require_transaction);
    suite.container_test(
        "connections_share_transaction",
        connections_share_transaction,
    );
    suite.container_test(
        "nested_transactions_are_rejected",
        nested_transactions_are_rejected,
    );
    suite.container_test("read_only_rejects_writes", read_only_rejects_writes);
    suite.container_test("read_only_keeps_snapshot", read_only_keeps_snapshot);
    suite.container_test(
        "uncommitted_writes_are_isolated",
        uncommitted_writes_are_isolated,
    );
    suite.container_test(
        "rollback_discards_user_and_admin",
        rollback_discards_user_and_admin,
    );
    suite.container_test(
        "commit_publishes_user_and_admin",
        commit_publishes_user_and_admin,
    );
    suite.container_test(
        "repository_never_falls_back_to_pool",
        repository_never_falls_back_to_pool,
    );
    suite.container_test("cancelled_transaction", cancelled_transaction);
}

pub(super) fn new_admin() -> NewUser {
    NewUser {
        email: "admin@example.org".into(),
        username: "admin".into(),
        first_name: "Ada".into(),
        last_name: None,
        password: "test-password".into(),
    }
}

async fn existing_admin_blocks_creation(app: Container) {
    let request = DbRequest::new(&app).await;

    initialize_admin(&request).await;

    let candidate = NewUser {
        username: "second".into(),
        email: "second@example.org".into(),
        ..new_admin()
    };
    let result = request
        .tx
        .read_write(async {
            let result = request.admins.initialize(candidate).await;
            // Check before rollback so it cannot hide an unintended user insert.
            assert!(!request.users.username_exists("second").await?);
            result
        })
        .await;
    assert!(matches!(result, Err(Error::Initialized)));
    request.close().await;
}

async fn initialize_admin(request: &DbRequest) -> Admin {
    request
        .tx
        .read_write(request.admins.initialize(new_admin()))
        .await
        .unwrap()
}

async fn username_constraint_returns_attempted_value(app: Container) {
    let request = DbRequest::new(&app).await;
    let admin = initialize_admin(&request).await;
    let mut duplicate = request.reader.get(admin.id).await.unwrap();
    duplicate.id = uuid::Uuid::now_v7();
    duplicate.email = "second@example.org".into();

    // Bypass the availability check to exercise the unique constraint deterministically.
    let result = request
        .tx
        .read_write(request.users.add(&duplicate, "test-hash"))
        .await;

    assert!(
        matches!(result, Err(Error::UsernameTaken { username }) if username == duplicate.username)
    );
    request.close().await;
}

async fn writes_require_transaction(app: Container) {
    let request = app.enter_build().unwrap();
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

    request.close().await;
}

async fn connections_share_transaction(app: Container) {
    let request = app.enter_build().unwrap();
    let tx: Arc<dyn TxManager> = request.get::<SeaOrmTxManager>().await.unwrap();
    let db = request.get::<TransactionalConnection>().await.unwrap();
    let reader = request.get::<ReadConnection>().await.unwrap();

    tx.read_write(async {
        // Only the connection that created the temporary table can see it.
        db.execute_unprepared("CREATE TEMP TABLE pending (id int) ON COMMIT DROP")
            .await?;
        db.execute_raw(raw_sql!(Postgres, "INSERT INTO pending VALUES (1), (2)"))
            .await?;
        let pending = raw_sql!(Postgres, "SELECT id FROM pending");
        assert_eq!(db.query_all_raw(pending.clone()).await?.len(), 2);
        assert_eq!(reader.query_all_raw(pending).await?.len(), 2);
        Ok(())
    })
    .await
    .unwrap();

    let select = raw_sql!(Postgres, "SELECT 1");
    assert!(matches!(
        db.query_one_raw(select.clone()).await,
        Err(DbErr::Custom(_))
    ));
    assert!(reader.query_one_raw(select).await.unwrap().is_some());
    request.close().await;
}

async fn nested_transactions_are_rejected(app: Container) {
    let request = DbRequest::new(&app).await;
    request
        .tx
        .read_write(async {
            assert!(request.tx.read_only(async { Ok(()) }).await.is_err());
            assert!(request.tx.read_write(async { Ok(()) }).await.is_err());
            request.admins.initialize(new_admin()).await
        })
        .await
        .unwrap();
    assert!(request.admin_reader.initialized().await.unwrap());
    request.close().await;
}

async fn read_only_rejects_writes(app: Container) {
    let request = DbRequest::new(&app).await;
    let admin = initialize_admin(&request).await;
    let user = request.reader.get(admin.id).await.unwrap();

    let result = request.tx.read_only(request.users.update(&user)).await;

    let Err(Error::Unexpected(error)) = result else {
        panic!("Expected PostgreSQL to reject the update");
    };
    let Some(DbErr::Exec(RuntimeErr::SqlxError(err)) | DbErr::Query(RuntimeErr::SqlxError(err))) =
        error.downcast_ref::<DbErr>()
    else {
        panic!("Expected a SQL error, got {error}");
    };
    let code = err.as_database_error().and_then(|db| db.code());
    assert_eq!(code.as_deref(), Some("25006")); // read_only_sql_transaction
    request
        .tx
        .read_write(request.users.update(&user))
        .await
        .unwrap();
    request.close().await;
}

async fn read_only_keeps_snapshot(app: Container) {
    let first = DbRequest::new(&app).await;
    let second = DbRequest::new(&app).await;

    first
        .tx
        .read_only(async {
            assert!(!first.admin_reader.initialized().await?);
            let admin = second
                .tx
                .read_write(second.admins.initialize(new_admin()))
                .await?;
            assert!(!first.admin_reader.initialized().await?);
            assert!(matches!(
                first.reader.get(admin.id).await,
                Err(Error::UserNotFound)
            ));
            Ok(())
        })
        .await
        .unwrap();

    assert!(first.admin_reader.initialized().await.unwrap());
    first.close().await;
    second.close().await;
}

async fn uncommitted_writes_are_isolated(app: Container) {
    let first = DbRequest::new(&app).await;
    let second = DbRequest::new(&app).await;

    first
        .tx
        .read_write(async {
            let admin = first.admins.initialize(new_admin()).await?;
            assert!(first.admin_reader.initialized().await?);
            assert_eq!(first.reader.get(admin.id).await?.username, "admin");
            assert!(!second.admin_reader.initialized().await?);
            assert!(matches!(
                second.reader.get(admin.id).await,
                Err(Error::UserNotFound)
            ));
            Ok(())
        })
        .await
        .unwrap();
    first.close().await;
    second.close().await;
}

async fn rollback_discards_user_and_admin(app: Container) {
    let request = DbRequest::new(&app).await;
    let mut id = None;
    let result = request
        .tx
        .read_write(async {
            id = Some(request.admins.initialize(new_admin()).await?.id);
            Err::<(), _>(Error::Forbidden)
        })
        .await;

    assert!(matches!(result, Err(Error::Forbidden)));
    assert!(!request.admin_reader.initialized().await.unwrap());
    assert!(matches!(
        request.reader.get(id.unwrap()).await,
        Err(Error::UserNotFound)
    ));
    initialize_admin(&request).await;
    request.close().await;
}

async fn commit_publishes_user_and_admin(app: Container) {
    let first = DbRequest::new(&app).await;
    let second = DbRequest::new(&app).await;
    assert!(!second.admin_reader.initialized().await.unwrap());

    let admin = initialize_admin(&first).await;

    assert!(second.admin_reader.initialized().await.unwrap());
    assert_eq!(second.reader.get(admin.id).await.unwrap().username, "admin");
    first.close().await;
    second.close().await;
}

async fn repository_never_falls_back_to_pool(app: Container) {
    let request = DbRequest::new(&app).await;
    let admin = initialize_admin(&request).await;
    let mut user = request.reader.get(admin.id).await.unwrap();

    user.first_name = "Changed".into();
    assert!(request.users.update(&user).await.is_err());
    assert_eq!(request.reader.get(user.id).await.unwrap().first_name, "Ada");
    request.close().await;
}

async fn cancelled_transaction(app: Container) {
    let request = DbRequest::new(&app).await;
    let tx = request.tx.clone();
    let admins = request.admins.clone();
    let (inserted, wait_for_insert) = tokio::sync::oneshot::channel();
    let task = tokio::spawn(async move {
        tx.read_write(async {
            let admin = admins.initialize(new_admin()).await?;
            inserted.send(admin.id).unwrap();
            std::future::pending::<Result<()>>().await
        })
        .await
    });
    let id = wait_for_insert.await.unwrap();
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());

    // Retry in the same request to prove cancellation released the transaction and lock.
    tokio::time::timeout(
        std::time::Duration::from_secs(5),
        initialize_admin(&request),
    )
    .await
    .expect("cancelled transaction retained the admin lock");
    assert!(matches!(
        request.reader.get(id).await,
        Err(Error::UserNotFound)
    ));
    request.close().await;
}
