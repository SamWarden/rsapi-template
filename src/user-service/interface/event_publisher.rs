use async_trait::async_trait;
use serde::Serialize;
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

// Forward the original payload, even when the producer's schema has changed.
#[derive(Serialize)]
pub struct PendingEvent {
    pub id: Uuid,
    pub event_type: String,
    #[serde(with = "time::serde::rfc3339")]
    pub occurred_at: OffsetDateTime,
    pub data: Value,
}

#[async_trait]
pub trait EventPublisher: Send + Sync {
    /// Returns only after the broker acknowledges the message.
    async fn publish(&self, event: &PendingEvent) -> anyhow::Result<()>;
}
