use crate::{
    domain::errors::Result,
    interface::{
        reader::user::UserReader,
        repo::{admin::AdminRepo, session::SessionRepo, user::UserRepo},
    },
};
use async_trait::async_trait;
use std::sync::Arc;

pub type Transactions = Arc<Box<dyn TxManager>>;

#[async_trait]
pub trait TxManager: Send + Sync {
    fn reader(&self) -> Box<dyn UserReader + '_>;
    async fn begin(&self) -> Result<Box<dyn ActiveTxManager>>;
}

// An uncommitted transaction is rolled back on drop, including on cancellation.
#[async_trait]
pub trait ActiveTxManager: Send + Sync {
    fn users(&self) -> Box<dyn UserRepo + '_>;
    fn sessions(&self) -> Box<dyn SessionRepo + '_>;
    fn admins(&self) -> Box<dyn AdminRepo + '_>;
    async fn commit(self: Box<Self>) -> Result<()>;
}
