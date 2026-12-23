use std::sync::Mutex;
use time::OffsetDateTime;
use uuid::{ContextV7, Timestamp, Uuid};

/// Keep UUIDs ordered even when multiple IDs share the same millisecond.
#[derive(Default)]
pub struct IdGenerator {
    context: Mutex<ContextV7>,
}

impl IdGenerator {
    pub fn generate(&self, now: OffsetDateTime) -> Uuid {
        let context = self.context.lock().expect("UUID context lock poisoned");
        let timestamp = Timestamp::from_unix(
            &*context,
            now.unix_timestamp().try_into().unwrap_or_default(),
            now.nanosecond(),
        );
        Uuid::new_v7(timestamp)
    }
}
