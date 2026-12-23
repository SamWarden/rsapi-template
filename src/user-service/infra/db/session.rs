use sea_orm::{DatabaseConnection, DatabaseTransaction};
use std::sync::{Arc, Weak};
use tokio::sync::Mutex;

/// The transaction future owns the transaction so cancellation releases it immediately.
pub struct DbSession {
    pub(super) pool: Arc<DatabaseConnection>,
    pub(super) transaction: Mutex<Weak<DatabaseTransaction>>,
}

impl DbSession {
    pub fn new(pool: Arc<DatabaseConnection>) -> Self {
        Self {
            pool,
            transaction: Mutex::new(Weak::new()),
        }
    }
}
