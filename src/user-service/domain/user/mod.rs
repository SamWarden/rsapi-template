mod entities;
mod service;
use super::errors::Result;
use async_trait::async_trait;
pub use entities::{Status, User};
pub use service::{NewUser, ProfileUpdate, UserService};
use uuid::Uuid;

#[async_trait]
pub trait UserRepo: Send + Sync {
    async fn acquire(&self, id: Uuid) -> Result<User>;
    async fn username_exists(&self, username: &str) -> Result<bool>;
    async fn add(&self, user: &User, password_hash: &str) -> Result<()>;
    async fn save(&self, user: &User) -> Result<()>;
}
