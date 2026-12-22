use super::{
    reader::SeaOrmUserReader,
    repos::{Admins, Sessions, Users},
};
use crate::domain::admin::AdminRepo;
use crate::{
    application::db::{ActiveTxManager, TxManager, UserReader},
    domain::{errors::Result, session::SessionRepo, user::UserRepo},
};
use async_trait::async_trait;
use sea_orm::{DatabaseConnection, DatabaseTransaction, TransactionTrait};
use std::sync::Arc;

pub struct SeaOrmTxManager(pub Arc<DatabaseConnection>);
struct Active(DatabaseTransaction);

#[async_trait]
impl TxManager for SeaOrmTxManager {
    fn reader(&self) -> Box<dyn UserReader + '_> {
        Box::new(SeaOrmUserReader(&self.0))
    }

    async fn begin(&self) -> Result<Box<dyn ActiveTxManager>> {
        Ok(Box::new(Active(self.0.begin().await?)))
    }
}

#[async_trait]
impl ActiveTxManager for Active {
    fn users(&self) -> Box<dyn UserRepo + '_> {
        Box::new(Users(&self.0))
    }

    fn sessions(&self) -> Box<dyn SessionRepo + '_> {
        Box::new(Sessions(&self.0))
    }

    fn admins(&self) -> Box<dyn AdminRepo + '_> {
        Box::new(Admins(&self.0))
    }

    async fn commit(self: Box<Self>) -> Result<()> {
        self.0.commit().await?;
        Ok(())
    }
}
