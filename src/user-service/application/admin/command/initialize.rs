use crate::{
    application::{auth::prepare_registration, user::dto::Registration},
    domain::{admin::AdminService, errors::Result},
    interface::{handler::CommandHandler, password_hasher::PasswordHasher, tx_manager::TxManager},
};
use serde::Serialize;
use std::sync::Arc;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Serialize, ToSchema)]
pub struct InitializedAdmin {
    pub user_id: Uuid,
}

pub struct InitializeHandler {
    pub tx: Arc<dyn TxManager>,
    pub admin_service: Arc<AdminService>,
    pub password_hasher: Arc<dyn PasswordHasher>,
}

impl CommandHandler<Registration> for InitializeHandler {
    type Output = InitializedAdmin;
    async fn handle(&self, input: Registration) -> Result<InitializedAdmin> {
        let input = prepare_registration(input, self.password_hasher.as_ref()).await?;
        self.tx.begin().await?;
        let user = self.admin_service.initialize(input).await?;
        self.tx.commit().await?;
        tracing::info!(user_id = %user.id, "Administrator initialized");
        Ok(InitializedAdmin { user_id: user.id })
    }
}
