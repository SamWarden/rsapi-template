use crate::domain::errors::Result;
use sea_orm::{DatabaseConnection, DatabaseExecutor, DatabaseTransaction};
use std::sync::Arc;
use tokio::sync::{MappedMutexGuard, Mutex, MutexGuard};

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

    pub(super) async fn require_transaction(
        &self,
    ) -> Result<MappedMutexGuard<'_, DatabaseTransaction>> {
        MutexGuard::try_map(self.transaction.lock().await, Option::as_mut).map_err(|_| {
            anyhow::anyhow!("Repository operation requires an active transaction").into()
        })
    }

    pub(super) async fn read(&self) -> ReadConnection<'_> {
        ReadConnection {
            pool: &self.pool,
            transaction: self.transaction.lock().await,
        }
    }
}

pub(super) struct ReadConnection<'a> {
    pool: &'a DatabaseConnection,
    transaction: MutexGuard<'a, Option<DatabaseTransaction>>,
}

impl ReadConnection<'_> {
    pub(super) fn executor(&self) -> DatabaseExecutor<'_> {
        match self.transaction.as_ref() {
            Some(tx) => tx.into(),
            None => self.pool.into(),
        }
    }
}
