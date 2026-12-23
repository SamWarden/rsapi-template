use crate::{
    application::user::access_control::UserAccessControl,
    domain::{
        errors::{Error, Result},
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
        let user = self
            .tx
            .read_write(async {
                let identity = self
                    .identity_provider
                    .get_identity()?
                    .ok_or(Error::Unauthorized)?;
                self.access_control
                    .ensure_can_change_user(identity, identity.user_id)
                    .await?;
                self.user_service.update(identity.user_id, profile).await
            })
            .await?;
        tracing::info!(user_id = %user.id, "Profile updated");
        Ok(user)
    }
}
