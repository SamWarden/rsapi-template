use super::db::new_admin;
use crate::fixtures::{DbRequest, Suite};
use async_trait::async_trait;
use froodi::async_impl::Container;
use sea_orm::{ConnectionTrait, DatabaseConnection, FromQueryResult, TransactionTrait, raw_sql};
use serde_json::{Value, json};
use std::env;
use time::{Duration, OffsetDateTime};
use user_service::{
    domain::{errors::Error, user::ProfileUpdate},
    infra::{clock::UtcClock, db::outbox, nats::JetStreamPublisher},
    interface::{
        event_publisher::{EventPublisher, PendingEvent},
        reader::admin::AdminReader,
        repo::user::UserRepo,
    },
    presentation::outbox::OutboxWorker,
};
use uuid::Uuid;

pub fn tests(suite: &mut Suite) {
    suite.container_test("domain_events", domain_events);
    suite.container_test("rollback", rollback);
    suite.container_test("partial_success_and_cleanup", partial_success_and_cleanup);
    suite.container_test("skips_locked_rows", skips_locked_rows);
    if let Ok(url) = env::var("TEST_NATS_URL") {
        suite.container_test("jetstream_retry", move |app| jetstream_retry(app, url));
    }
}

#[derive(FromQueryResult)]
struct Row {
    id: Uuid,
    event_type: String,
    occurred_at: OffsetDateTime,
    data: Value,
    published_at: Option<OffsetDateTime>,
}

struct Publisher {
    fail_admin: bool,
}

#[async_trait]
impl EventPublisher for Publisher {
    async fn publish(&self, event: &PendingEvent) -> anyhow::Result<()> {
        if self.fail_admin && event.event_type == "admin_initialized" {
            anyhow::bail!("no acknowledgement");
        }
        Ok(())
    }
}

async fn rows(db: &DatabaseConnection) -> Vec<Row> {
    Row::find_by_statement(raw_sql!(Postgres, "SELECT * FROM outbox ORDER BY id"))
        .all(db)
        .await
        .unwrap()
}

async fn initialize(app: &Container) -> Uuid {
    let request = DbRequest::new(app).await;
    let admin = request
        .tx
        .read_write(request.admins.initialize(new_admin()))
        .await
        .unwrap();
    request.close().await;
    admin.id
}

async fn domain_events(app: Container) {
    let now = OffsetDateTime::UNIX_EPOCH;
    app.get::<UtcClock>().await.unwrap().set_time(now);
    let id = initialize(&app).await;
    let request = DbRequest::new(&app).await;
    let users = &request.admins.user_service;
    request
        .tx
        .read_write(async {
            users
                .update(
                    id,
                    ProfileUpdate {
                        username: None,
                        first_name: Some("Alice".into()),
                        last_name: None,
                    },
                )
                .await?;
            users.deactivate_user(id).await?;
            users.deactivate_user(id).await?;
            users.activate_user(id).await?;
            users.activate_user(id).await
        })
        .await
        .unwrap();
    request.close().await;

    let db = app.get::<DatabaseConnection>().await.unwrap();
    let events = rows(&db).await;
    let types: Vec<_> = events.iter().map(|row| row.event_type.as_str()).collect();
    assert_eq!(
        types,
        [
            "user_created",
            "admin_initialized",
            "user_updated",
            "user_deactivated",
            "user_activated"
        ]
    );
    for row in events {
        assert_eq!(row.occurred_at, now);
        assert_eq!(row.data, json!({"user_id":id}));
        assert_eq!(row.published_at, None);
    }
}

async fn rollback(app: Container) {
    let request = DbRequest::new(&app).await;
    let db = app.get::<DatabaseConnection>().await.unwrap();
    let result = request
        .tx
        .read_write(async {
            request.admins.initialize(new_admin()).await?;
            assert!(rows(&db).await.is_empty());
            Err::<(), _>(Error::Forbidden)
        })
        .await;
    assert!(matches!(result, Err(Error::Forbidden)));
    assert!(rows(&db).await.is_empty());

    db.execute_unprepared("ALTER TABLE outbox ADD CHECK (event_type <> 'admin_initialized')")
        .await
        .unwrap();
    let result = request
        .tx
        .read_write(request.admins.initialize(new_admin()))
        .await;
    assert!(matches!(result, Err(Error::Unexpected(_))));
    assert!(rows(&db).await.is_empty());
    assert!(!request.admin_reader.initialized().await.unwrap());
    assert!(
        !request
            .tx
            .read_only(request.users.username_exists("admin"))
            .await
            .unwrap()
    );
    request.close().await;
}

async fn partial_success_and_cleanup(app: Container) {
    let db = app.get::<DatabaseConnection>().await.unwrap();
    let clock = app.get::<UtcClock>().await.unwrap();
    let start = OffsetDateTime::UNIX_EPOCH;
    clock.set_time(start);
    initialize(&app).await;
    let mut worker = OutboxWorker {
        db: &db,
        publisher: &Publisher { fail_admin: true },
        clock: clock.as_ref(),
        retention: None,
    };
    let published = start + Duration::days(1);
    clock.set_time(published);
    worker.run_once().await.unwrap();
    let events = rows(&db).await;
    assert_eq!(events[0].published_at, Some(published));
    assert_eq!(events[1].published_at, None);

    let later = published + Duration::days(7);
    clock.set_time(later);
    worker.run_once().await.unwrap();
    assert_eq!(rows(&db).await[0].published_at, Some(published));
    worker.retention = Some(Duration::days(7));
    worker.run_once().await.unwrap();
    let pending = rows(&db).await;
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].id, events[1].id);
    assert_eq!(pending[0].published_at, None);

    worker.publisher = &Publisher { fail_admin: false };
    worker.run_once().await.unwrap();
    assert_eq!(rows(&db).await[0].published_at, Some(later));
}

async fn skips_locked_rows(app: Container) {
    let db = app.get::<DatabaseConnection>().await.unwrap();
    initialize(&app).await;
    let tx = db.begin().await.unwrap();
    tx.query_one_raw(raw_sql!(
        Postgres,
        "SELECT id FROM outbox WHERE event_type = 'user_created' FOR UPDATE"
    ))
    .await
    .unwrap()
    .unwrap();
    let worker = OutboxWorker {
        db: &db,
        clock: &UtcClock::default(),
        publisher: &Publisher { fail_admin: false },
        retention: None,
    };
    tokio::time::timeout(std::time::Duration::from_secs(3), worker.run_once())
        .await
        .unwrap()
        .unwrap();
    let events = rows(&db).await;
    assert!(events[0].published_at.is_none());
    assert!(events[1].published_at.is_some());
    tx.rollback().await.unwrap();
    worker.run_once().await.unwrap();
    assert!(rows(&db).await[0].published_at.is_some());
}

async fn jetstream_retry(app: Container, url: String) {
    let db = app.get::<DatabaseConnection>().await.unwrap();
    let publisher = JetStreamPublisher::connect(&url).await.unwrap();
    let js = async_nats::jetstream::new(async_nats::connect(url).await.unwrap());
    initialize(&app).await;

    // Lose the database transaction after the broker has accepted the batch.
    let tx = db.begin().await.unwrap();
    let events = outbox::pending(&tx).await.unwrap();
    for event in &events {
        publisher.publish(event).await.unwrap();
    }
    tx.rollback().await.unwrap();
    let mut users = js.get_stream("USERS").await.unwrap();
    let mut admins = js.get_stream("ADMINS").await.unwrap();
    let worker = OutboxWorker {
        db: &db,
        clock: &UtcClock::default(),
        publisher: &publisher,
        retention: None,
    };
    worker.run_once().await.unwrap();
    assert!(rows(&db).await.iter().all(|row| row.published_at.is_some()));

    for (stream, subject, event) in [
        (&mut users, "users.created", &events[0]),
        (&mut admins, "admins.initialized", &events[1]),
    ] {
        let before = stream.cached_info().state.messages;
        assert_eq!(stream.info().await.unwrap().state.messages, before);
        let message = stream
            .get_last_raw_message_by_subject(subject)
            .await
            .unwrap();
        assert_eq!(
            message.headers.get("Nats-Msg-Id").unwrap().as_str(),
            event.id.to_string()
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&message.payload).unwrap(),
            serde_json::to_value(event).unwrap()
        );
    }
}
