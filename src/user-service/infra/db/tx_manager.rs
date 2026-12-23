use super::session::DbSession;
use crate::{
    domain::errors::Result,
    interface::tx_manager::{TxManager, TxMode, TxOperation},
};
use async_trait::async_trait;
use sea_orm::{AccessMode, IsolationLevel, TransactionTrait};
use std::sync::Arc;

pub struct SeaOrmTxManager {
    pub session: Arc<DbSession>,
}

#[async_trait]
impl TxManager for SeaOrmTxManager {
    async fn run(&self, mode: TxMode, operation: TxOperation<'_>) -> Result<()> {
        let (isolation, access) = match mode {
            TxMode::ReadWrite => (IsolationLevel::ReadCommitted, AccessMode::ReadWrite),
            TxMode::ReadOnly => (IsolationLevel::RepeatableRead, AccessMode::ReadOnly),
        };
        let tx = {
            let mut active = self.session.transaction.lock().await;
            if active.upgrade().is_some() {
                return Err(anyhow::anyhow!("Transaction already active").into());
            }
            let tx = Arc::new(
                self.session
                    .pool
                    .begin_with_config(Some(isolation), Some(access))
                    .await?,
            );
            *active = Arc::downgrade(&tx);
            tx
        };

        let result = operation.await;
        let tx = Arc::try_unwrap(tx)
            .map_err(|_| anyhow::anyhow!("Transaction still in use by a database operation"))?;
        match result {
            Ok(()) => tx.commit().await?,
            Err(error) => {
                tx.rollback().await?;
                return Err(error);
            }
        }
        Ok(())
    }
}
