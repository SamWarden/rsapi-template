use crate::{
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
    pub target: Option<Uuid>,
    pub profile: ProfileUpdate,
}

pub struct UpdateUserHandler {
    pub tx: Arc<dyn TxManager>,
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub user_service: Arc<UserService>,
}

impl CommandHandler<(&str, UpdateUser)> for UpdateUserHandler {
    type Output = User;
    async fn handle(&self, (token, command): (&str, UpdateUser)) -> Result<User> {
        let id = self
            .identity_provider
            .current(token)
            .await?
            .user_id(command.target)?;
        self.tx.begin().await?;
        let user = self.user_service.update(id, command.profile).await?;
        self.tx.commit().await?;
        tracing::info!(%id, "Profile updated");
        Ok(user)
    }
}
