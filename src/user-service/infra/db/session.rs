use sea_orm::{DatabaseConnection, DatabaseTransaction};
use std::sync::Arc;
use tokio::sync::Mutex;

/// Shared only within a request. SeaORM rolls back an unfinished transaction on drop.
pub struct DbSession {
    pub(super) pool: Arc<DatabaseConnection>,
    pub(super) transaction: Mutex<Option<DatabaseTransaction>>,
}

impl DbSession {
    pub fn new(pool: Arc<DatabaseConnection>) -> Self {
        Self {
            pool,
            transaction: Mutex::new(None),
        }
    }
}
