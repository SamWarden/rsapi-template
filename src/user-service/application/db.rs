use async_trait::async_trait;
use std::sync::Arc;
use uuid::Uuid;

use super::{
    auth::Identity,
    user::{dto::Page, query::get_users::ListUsers},
};
use crate::domain::{
    admin::AdminRepo,
    errors::Result,
    session::SessionRepo,
    user::{User, UserRepo},
};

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

#[async_trait]
pub trait UserReader: Send + Sync {
    async fn credentials(&self, email: &str) -> Result<(Uuid, String)>;
    async fn initialized(&self) -> Result<bool>;
    async fn authenticate(&self, identity: Identity) -> Result<bool>;
    async fn get(&self, id: Uuid) -> Result<User>;
    async fn list(&self, query: ListUsers) -> Result<Page>;
}
