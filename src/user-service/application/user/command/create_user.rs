use crate::{
    application::{
        auth::prepare_registration,
        user::{access_control::UserAccessControl, dto::Registration},
    },
    domain::{
        errors::{Error, Result},
        user::UserService,
    },
    interface::{
        handler::CommandHandler, identity_provider::IdentityProvider,
        password_hasher::PasswordHasher, tx_manager::TxManager,
    },
};
use serde::Serialize;
use std::sync::Arc;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, ToSchema)]
pub struct CreatedUser {
    pub user_id: Uuid,
}

pub struct CreateUserHandler {
    pub tx: Arc<dyn TxManager>,
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub access_control: Arc<UserAccessControl>,
    pub user_service: Arc<UserService>,
    pub password_hasher: Arc<dyn PasswordHasher>,
}

impl CommandHandler<Registration> for CreateUserHandler {
    type Output = CreatedUser;

    async fn handle(&self, input: Registration) -> Result<CreatedUser> {
        let identity = self
            .identity_provider
            .get_identity()?
            .ok_or(Error::Unauthorized)?;

        let user = self
            .tx
            .read_write(async {
                self.access_control.ensure_can_create_user(identity).await?;
                let input = prepare_registration(input, self.password_hasher.as_ref()).await?;
                self.user_service.create(input).await
            })
            .await?;
        tracing::info!(user_id = %user.id, actor = %identity.user_id, "User created");
        Ok(CreatedUser { user_id: user.id })
    }
}
