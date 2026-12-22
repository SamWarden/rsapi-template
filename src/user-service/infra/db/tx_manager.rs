use super::{
    reader::SeaOrmUserReader,
    repos::{Admins, Sessions, Users},
};
use crate::{
    domain::errors::Result,
    interface::{
        reader::user::UserReader,
        repo::{admin::AdminRepo, session::SessionRepo, user::UserRepo},
        tx_manager::{ActiveTxManager, TxManager},
    },
};
use async_trait::async_trait;
use sea_orm::{DatabaseConnection, DatabaseTransaction, TransactionTrait};
use std::sync::Arc;

pub struct SeaOrmTxManager {
    pub pool: Arc<DatabaseConnection>,
}

struct Active {
    transaction: DatabaseTransaction,
}

#[async_trait]
impl TxManager for SeaOrmTxManager {
    fn reader(&self) -> Box<dyn UserReader + '_> {
        Box::new(SeaOrmUserReader {
            connection: &self.pool,
        })
    }

    async fn begin(&self) -> Result<Box<dyn ActiveTxManager>> {
        Ok(Box::new(Active {
            transaction: self.pool.begin().await?,
        }))
    }
}

#[async_trait]
impl ActiveTxManager for Active {
    fn users(&self) -> Box<dyn UserRepo + '_> {
        Box::new(Users {
            transaction: &self.transaction,
        })
    }

    fn sessions(&self) -> Box<dyn SessionRepo + '_> {
        Box::new(Sessions {
            transaction: &self.transaction,
        })
    }

    fn admins(&self) -> Box<dyn AdminRepo + '_> {
        Box::new(Admins {
            transaction: &self.transaction,
        })
    }

    async fn commit(self: Box<Self>) -> Result<()> {
        self.transaction.commit().await?;
        Ok(())
    }
}
