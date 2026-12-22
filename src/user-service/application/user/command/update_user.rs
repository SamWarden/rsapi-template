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
        let identity = self.identity_provider.get_identity()?;
        let user_id = self
            .access_control
            .ensure_can_change_user(identity, Some(command.user_id))
            .await?;
        update_profile(
            self.tx.as_ref(),
            &self.user_service,
            user_id,
            command.profile,
        )
        .await
    }
}

pub(super) async fn update_profile(
    tx: &dyn TxManager,
    user_service: &UserService,
    user_id: Uuid,
    profile: ProfileUpdate,
) -> Result<User> {
    tx.begin().await?;
    let user = user_service.update(user_id, profile).await?;
    tx.commit().await?;
    tracing::info!(%user_id, "Profile updated");
    Ok(user)
}
