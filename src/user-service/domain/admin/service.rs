use super::Admin;
use crate::domain::{
    errors::{Error, Result},
    event::{Event, EventType},
    user::{NewUser, UserService},
};
use crate::interface::{
    clock::Clock,
    repo::{admin::AdminRepo, event::EventRepo},
};
use std::sync::Arc;

pub struct AdminService {
    pub clock: Arc<dyn Clock>,
    pub event_repo: Arc<dyn EventRepo>,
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
        self.event_repo
            .add(Event::new(
                EventType::AdminInitialized,
                self.clock.now(),
                admin.id,
            ))
            .await?;
        Ok(admin)
    }
}
