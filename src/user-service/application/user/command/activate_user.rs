use crate::{
    application::user::access_control::UserAccessControl,
    domain::{
        errors::{Error, Result},
        user::UserService,
    },
    interface::{
        handler::CommandHandler, identity_provider::IdentityProvider, tx_manager::TxManager,
    },
};
use std::sync::Arc;
use uuid::Uuid;

pub struct ActivateUser {
    pub user_id: Uuid,
}

pub struct ActivateUserHandler {
    pub tx: Arc<dyn TxManager>,
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub access_control: Arc<UserAccessControl>,
    pub user_service: Arc<UserService>,
}

impl CommandHandler<ActivateUser> for ActivateUserHandler {
    type Output = ();

    async fn handle(&self, command: ActivateUser) -> Result<()> {
        let identity = self
            .tx
            .read_write(async {
                let identity = self
                    .identity_provider
                    .get_identity()?
                    .ok_or(Error::Unauthorized)?;
                self.access_control
                    .ensure_can_activate_user(identity)
                    .await?;
                self.user_service.activate_user(command.user_id).await?;
                Ok(identity)
            })
            .await?;
        tracing::info!(
            user_id = %command.user_id,
            actor = %identity.user_id,
            active = true,
            "User activated"
        );
        Ok(())
    }
}
