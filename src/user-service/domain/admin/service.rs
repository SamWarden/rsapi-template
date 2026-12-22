use crate::domain::{
    errors::{Error, Result},
    user::{NewUser, User, UserService},
};
use crate::interface::repo::admin::AdminRepo;
use std::sync::Arc;

pub struct AdminService {
    pub user_service: Arc<UserService>,
    pub admin_repo: Arc<dyn AdminRepo>,
}

impl AdminService {
    pub async fn initialize(&self, input: NewUser) -> Result<User> {
        if self.admin_repo.initialized_for_update().await? {
            return Err(Error::Initialized);
        }
        let user = self.user_service.create(input).await?;
        self.admin_repo.add(user.id).await?;
        Ok(user)
    }
}
