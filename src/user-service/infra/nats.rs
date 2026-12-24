use crate::{
    domain::event::EventType,
    interface::event_publisher::{EventPublisher, PendingEvent},
};
use async_nats::jetstream::{self, message::PublishMessage, stream};
use async_trait::async_trait;
use std::time::Duration;

const USERS: &str = "USERS";
const ADMINS: &str = "ADMINS";
const DUPLICATE_WINDOW: Duration = Duration::from_hours(24);

pub struct JetStreamPublisher {
    context: jetstream::Context,
}

impl JetStreamPublisher {
    pub async fn connect(url: &str) -> anyhow::Result<Self> {
        let context = jetstream::new(async_nats::connect(url).await?);
        for (name, subject) in [(USERS, "users.*"), (ADMINS, "admins.*")] {
            let stream = context
                .get_or_create_stream(stream::Config {
                    name: name.into(),
                    subjects: vec![subject.into()],
                    duplicate_window: DUPLICATE_WINDOW,
                    ..Default::default()
                })
                .await?;
            anyhow::ensure!(
                stream.cached_info().config.duplicate_window >= DUPLICATE_WINDOW,
                "JetStream stream {name} requires a duplicate window of at least 24h"
            );
        }
        Ok(Self { context })
    }
}

#[async_trait]
impl EventPublisher for JetStreamPublisher {
    async fn publish(&self, event: &PendingEvent) -> anyhow::Result<()> {
        let (stream, subject) = match event.event_type.parse::<EventType>()? {
            EventType::UserCreated => (USERS, "users.created"),
            EventType::UserUpdated => (USERS, "users.updated"),
            EventType::UserActivated => (USERS, "users.activated"),
            EventType::UserDeactivated => (USERS, "users.deactivated"),
            EventType::AdminInitialized => (ADMINS, "admins.initialized"),
        };
        let message = PublishMessage::build()
            .message_id(event.id.to_string())
            .expected_stream(stream)
            .payload(serde_json::to_vec(event)?.into());
        let ack = self.context.send_publish(subject, message).await?;
        // A duplicate acknowledgement also confirms that JetStream stored this UUID.
        ack.await?;
        Ok(())
    }
}
