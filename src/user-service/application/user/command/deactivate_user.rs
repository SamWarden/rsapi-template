use crate::{
    application::user::access_control::UserAccessControl,
    domain::{
        errors::{Error, Result},
        user::UserService,
    },
    interface::{
        handler::CommandHandler, identity_provider::IdentityProvider, repo::session::SessionRepo,
        tx_manager::TxManager,
    },
};
use std::sync::Arc;
use uuid::Uuid;

pub struct DeactivateUser {
    pub user_id: Uuid,
}

pub struct DeactivateUserHandler {
    pub tx: Arc<dyn TxManager>,
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub access_control: Arc<UserAccessControl>,
    pub user_service: Arc<UserService>,
    pub session_repo: Arc<dyn SessionRepo>,
}

impl CommandHandler<DeactivateUser> for DeactivateUserHandler {
    type Output = ();

    async fn handle(&self, command: DeactivateUser) -> Result<()> {
        let identity = self
            .tx
            .read_write(async {
                let identity = self
                    .identity_provider
                    .get_identity()?
                    .ok_or(Error::Unauthorized)?;
                self.access_control
                    .ensure_can_deactivate_user(identity, command.user_id)
                    .await?;
                self.user_service.deactivate_user(command.user_id).await?;
                self.session_repo.revoke_all(command.user_id).await?;
                Ok(identity)
            })
            .await?;
        tracing::info!(
            user_id = %command.user_id,
            actor = %identity.user_id,
            active = false,
            "User deactivated"
        );
        Ok(())
    }
}
