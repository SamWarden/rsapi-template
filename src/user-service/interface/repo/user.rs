use crate::domain::{errors::Result, user::User};
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait UserRepo: Send + Sync {
    async fn acquire(&self, id: Uuid) -> Result<User>;
    async fn username_exists(&self, username: &str) -> Result<bool>;
    async fn add(&self, user: &User, password_hash: &str) -> Result<()>;
    async fn update(&self, user: &User) -> Result<()>;
}
