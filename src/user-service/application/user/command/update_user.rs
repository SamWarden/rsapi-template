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
use uuid::Uuid;

pub struct UpdateUser {
    pub user_id: Uuid,
    pub profile: ProfileUpdate,
}

pub struct UpdateUserHandler {
    pub tx: Arc<dyn TxManager>,
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub access_control: Arc<UserAccessControl>,
    pub user_service: Arc<UserService>,
}

impl CommandHandler<UpdateUser> for UpdateUserHandler {
    type Output = User;

    async fn handle(&self, command: UpdateUser) -> Result<User> {
        let user = self
            .tx
            .read_write(async {
                let identity = self
                    .identity_provider
                    .get_identity()?
                    .ok_or(Error::Unauthorized)?;
                self.access_control
                    .ensure_can_change_user(identity, command.user_id)
                    .await?;
                self.user_service
                    .update(command.user_id, command.profile)
                    .await
            })
            .await?;
        tracing::info!(user_id = %user.id, "Profile updated");
        Ok(user)
    }
}
