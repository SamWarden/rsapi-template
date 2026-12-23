use crate::{
    application::user::dto::Registration,
    domain::{admin::AdminService, errors::Result},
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
}

impl CommandHandler<Registration> for InitializeHandler {
    type Output = InitializedAdmin;
    async fn handle(&self, input: Registration) -> Result<InitializedAdmin> {
        let admin = self
            .tx
            .read_write(self.admin_service.initialize(input.into()))
            .await?;
        tracing::info!(user_id = %admin.id, "Administrator initialized");
        Ok(InitializedAdmin { user_id: admin.id })
    }
}
