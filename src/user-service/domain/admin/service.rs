use crate::domain::{
    errors::{Error, Result},
    user::{NewUser, User, UserService},
};
use crate::interface::repo::{admin::AdminRepo, user::UserRepo};

pub struct AdminService<'a> {
    pub user_repo: &'a dyn UserRepo,
    pub admin_repo: &'a dyn AdminRepo,
}

impl AdminService<'_> {
    pub async fn initialize(&self, input: NewUser) -> Result<User> {
        if self.admin_repo.initialized_for_update().await? {
            return Err(Error::Initialized);
        }
        let user = UserService {
            user_repo: self.user_repo,
        }
        .create(input)
        .await?;
        self.admin_repo.add(user.id).await?;
        Ok(user)
    }
}
