use crate::{
    application::{
        auth::Identity,
        user::{dto::Page, query::get_users::ListUsers},
    },
    domain::{errors::Result, user::User},
};
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait UserReader: Send + Sync {
    async fn credentials(&self, email: &str) -> Result<(Uuid, String)>;
    async fn initialized(&self) -> Result<bool>;
    async fn authenticate(&self, identity: Identity) -> Result<bool>;
    async fn get(&self, id: Uuid) -> Result<User>;
    async fn list(&self, query: ListUsers) -> Result<Page>;
}
