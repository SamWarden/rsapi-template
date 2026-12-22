use super::session::DbSession;
use crate::{domain::errors::Result, interface::tx_manager::TxManager};
use async_trait::async_trait;
use sea_orm::TransactionTrait;
use std::sync::Arc;

pub struct SeaOrmTxManager {
    pub session: Arc<DbSession>,
}

#[async_trait]
impl TxManager for SeaOrmTxManager {
    async fn begin(&self) -> Result<()> {
        let mut transaction = self.session.transaction.lock().await;
        if transaction.is_some() {
            return Err(anyhow::anyhow!("Transaction already active").into());
        }
        *transaction = Some(self.session.pool.begin().await?);
        Ok(())
    }

    async fn commit(&self) -> Result<()> {
        let mut transaction = self.session.transaction.lock().await;
        let tx = transaction
            .take()
            .ok_or_else(|| anyhow::anyhow!("No transaction to commit"))?;
        tx.commit().await?;
        Ok(())
    }

    async fn rollback(&self) -> Result<()> {
        let mut transaction = self.session.transaction.lock().await;
        let tx = transaction
            .take()
            .ok_or_else(|| anyhow::anyhow!("No transaction to roll back"))?;
        tx.rollback().await?;
        Ok(())
    }
}
