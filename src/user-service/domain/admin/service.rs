use super::Admin;
use crate::domain::{
    errors::{Error, Result},
    user::{NewUser, UserService},
};
use crate::interface::repo::admin::AdminRepo;
use std::sync::Arc;

pub struct AdminService {
    pub user_service: Arc<UserService>,
    pub admin_repo: Arc<dyn AdminRepo>,
}

impl AdminService {
    pub async fn initialize(&self, input: NewUser) -> Result<Admin> {
        if self.admin_repo.any_exists_for_update().await? {
            return Err(Error::Initialized);
        }
        let user = self.user_service.create(input).await?;
        let admin = Admin { id: user.id };
        self.admin_repo.add(&admin).await?;
        Ok(admin)
    }
}
