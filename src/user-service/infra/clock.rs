use crate::interface::clock::Clock;
use std::sync::RwLock;
use time::{OffsetDateTime, UtcOffset};

#[derive(Default)]
pub struct UtcClock {
    fixed_time: RwLock<Option<OffsetDateTime>>,
}

impl Clock for UtcClock {
    fn now(&self) -> OffsetDateTime {
        self.fixed_time
            .read()
            .expect("clock lock poisoned")
            .unwrap_or_else(OffsetDateTime::now_utc)
    }
}

impl UtcClock {
    /// Freeze this application's clock in tests. Services only receive the read-only Clock.
    pub fn set_time(&self, time: OffsetDateTime) {
        let utc = time.to_offset(UtcOffset::UTC);
        *self.fixed_time.write().expect("clock lock poisoned") = Some(utc);
    }
}
