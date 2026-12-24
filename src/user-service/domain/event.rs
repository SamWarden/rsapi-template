use serde::Serialize;
use strum::{Display, EnumString};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Display, EnumString)]
#[strum(serialize_all = "snake_case")]
pub enum EventType {
    UserCreated,
    UserUpdated,
    UserActivated,
    UserDeactivated,
    AdminInitialized,
}

pub struct Event {
    pub id: Uuid,
    pub event_type: EventType,
    pub occurred_at: OffsetDateTime,
    pub data: EventData,
}

#[derive(Serialize)]
pub struct EventData {
    pub user_id: Uuid,
}

impl Event {
    pub fn new(event_type: EventType, occurred_at: OffsetDateTime, user_id: Uuid) -> Self {
        Self {
            id: Uuid::now_v7(),
            event_type,
            occurred_at,
            data: EventData { user_id },
        }
    }
}
