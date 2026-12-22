use super::update_user::update_profile;
use crate::{
    application::user::access_control::UserAccessControl,
    domain::{
        errors::Result,
        user::{ProfileUpdate, User, UserService},
    },
    interface::{
        handler::CommandHandler, identity_provider::IdentityProvider, tx_manager::TxManager,
    },
};
use std::sync::Arc;

pub struct UpdateUserMeHandler {
    pub tx: Arc<dyn TxManager>,
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub access_control: Arc<UserAccessControl>,
    pub user_service: Arc<UserService>,
}

impl CommandHandler<ProfileUpdate> for UpdateUserMeHandler {
    type Output = User;

    async fn handle(&self, profile: ProfileUpdate) -> Result<User> {
        let actor = self.identity_provider.current().await?;
        let user_id = actor.identity.user_id;
        self.access_control
            .ensure_can_change_user(&actor, user_id)?;
        update_profile(self.tx.as_ref(), &self.user_service, user_id, profile).await
    }
}
