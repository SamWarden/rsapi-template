use super::{
    errors::{Error, Result},
    user::{NewUser, User, UserRepo, UserService},
};
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait AdminRepo: Send + Sync {
    async fn initialized_for_update(&self) -> Result<bool>;
    async fn add(&self, id: Uuid) -> Result<()>;
}

pub struct AdminService<'a> {
    pub users: &'a dyn UserRepo,
    pub admins: &'a dyn AdminRepo,
}

impl AdminService<'_> {
    pub async fn initialize(&self, input: NewUser) -> Result<User> {
        if self.admins.initialized_for_update().await? {
            return Err(Error::Initialized);
        }
        let user = UserService(self.users).create(input).await?;
        self.admins.add(user.id).await?;
        Ok(user)
    }
}
