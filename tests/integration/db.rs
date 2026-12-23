use crate::fixtures::{DbRequest, Suite};
use froodi::async_impl::Container;
use sea_orm::{ConnectionTrait, DbBackend, DbErr, raw_sql};
use user_service::{
    domain::{errors::Error, user::NewUser},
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
    suite.container_test("writes_require_transaction", writes_require_transaction);
    suite.container_test(
        "connections_share_transaction",
        connections_share_transaction,
    );
    suite.container_test("invalid_transaction_state", invalid_transaction_state);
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

async fn existing_admin_blocks_creation(app: Container) {
    let request = DbRequest::new(&app).await;

    request.tx.begin().await.unwrap();
    request.admins.initialize(new_admin()).await.unwrap();
    request.tx.commit().await.unwrap();

    let candidate = NewUser {
        username: "second".into(),
        email: "second@example.org".into(),
        ..new_admin()
    };
    request.tx.begin().await.unwrap();
    assert!(matches!(
        request.admins.initialize(candidate).await,
        Err(Error::Initialized)
    ));
    // Check before rollback so it cannot hide an unintended user insert.
    assert!(!request.users.username_exists("second").await.unwrap());
    request.tx.rollback().await.unwrap();
    request.close().await;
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
    let tx = request.get::<SeaOrmTxManager>().await.unwrap();
    let db = request.get::<TransactionalConnection>().await.unwrap();
    let reader = request.get::<ReadConnection>().await.unwrap();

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

    let select = raw_sql!(Postgres, "SELECT 1");
    assert!(matches!(
        db.query_one_raw(select.clone()).await,
        Err(DbErr::Custom(_))
    ));
    assert!(reader.query_one_raw(select).await.unwrap().is_some());
    request.close().await;
}

async fn invalid_transaction_state(app: Container) {
    let request = app.enter_build().unwrap();
    let tx = request.get::<SeaOrmTxManager>().await.unwrap();

    assert!(tx.commit().await.is_err());
    assert!(tx.rollback().await.is_err());
    tx.begin().await.unwrap();
    assert!(tx.begin().await.is_err());
    tx.rollback().await.unwrap();
    request.close().await;
}

async fn uncommitted_writes_are_isolated(app: Container) {
    let first = DbRequest::new(&app).await;
    let second = DbRequest::new(&app).await;

    first.tx.begin().await.unwrap();
    second.tx.begin().await.unwrap();
    let user = first.admins.initialize(new_admin()).await.unwrap();
    assert!(first.admin_reader.initialized().await.unwrap());
    assert_eq!(first.reader.get(user.id).await.unwrap().username, "admin");
    assert!(!second.admin_reader.initialized().await.unwrap());
    assert!(matches!(
        second.reader.get(user.id).await,
        Err(Error::UserNotFound)
    ));

    first.tx.rollback().await.unwrap();
    second.tx.commit().await.unwrap();
    first.close().await;
    second.close().await;
}

async fn rollback_discards_user_and_admin(app: Container) {
    let request = DbRequest::new(&app).await;
    request.tx.begin().await.unwrap();
    let user = request.admins.initialize(new_admin()).await.unwrap();

    request.tx.rollback().await.unwrap();

    assert!(!request.admin_reader.initialized().await.unwrap());
    assert!(matches!(
        request.reader.get(user.id).await,
        Err(Error::UserNotFound)
    ));
    request.close().await;
}

async fn commit_publishes_user_and_admin(app: Container) {
    let first = DbRequest::new(&app).await;
    let second = DbRequest::new(&app).await;
    assert!(!second.admin_reader.initialized().await.unwrap());
    first.tx.begin().await.unwrap();
    let user = first.admins.initialize(new_admin()).await.unwrap();

    first.tx.commit().await.unwrap();

    assert!(second.admin_reader.initialized().await.unwrap());
    assert_eq!(second.reader.get(user.id).await.unwrap().username, "admin");
    first.close().await;
    second.close().await;
}

async fn repository_never_falls_back_to_pool(app: Container) {
    let request = DbRequest::new(&app).await;
    request.tx.begin().await.unwrap();
    let mut user = request.admins.initialize(new_admin()).await.unwrap();
    request.tx.commit().await.unwrap();

    user.first_name = "Changed".into();
    assert!(request.users.update(&user).await.is_err());
    assert_eq!(request.reader.get(user.id).await.unwrap().first_name, "Ada");
    request.close().await;
}

async fn cancelled_transaction(app: Container) {
    let background = app.clone();
    let (inserted, wait_for_insert) = tokio::sync::oneshot::channel();
    let task = tokio::spawn(async move {
        let request = DbRequest::new(&background).await;
        request.tx.begin().await.unwrap();
        let user = request.admins.initialize(new_admin()).await.unwrap();
        inserted.send(user.id).unwrap();
        std::future::pending::<()>().await;
    });
    let id = wait_for_insert.await.unwrap();
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());

    // Retrying the same registration also proves that the initialization lock was released.
    let next = DbRequest::new(&app).await;
    next.tx.begin().await.unwrap();
    tokio::time::timeout(
        std::time::Duration::from_secs(5),
        next.admins.initialize(new_admin()),
    )
    .await
    .expect("cancelled request retained the admin lock")
    .unwrap();
    next.tx.commit().await.unwrap();
    assert!(matches!(
        next.reader.get(id).await,
        Err(Error::UserNotFound)
    ));
    next.close().await;
}
