use crate::{
    application::{auth::prepare_registration, user::dto::Registration},
    domain::{admin::AdminService, errors::Result, user::UserService},
    interface::{handler::CommandHandler, tx_manager::TxManager},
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
    pub user_service: Arc<UserService>,
}

impl CommandHandler<Registration> for InitializeHandler {
    type Output = InitializedAdmin;
    async fn handle(&self, input: Registration) -> Result<InitializedAdmin> {
        let input = prepare_registration(input, &self.user_service).await?;
        let user = self
            .tx
            .read_write(self.admin_service.initialize(input))
            .await?;
        tracing::info!(user_id = %user.id, "Administrator initialized");
        Ok(InitializedAdmin { user_id: user.id })
    }
}
