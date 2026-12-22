use crate::application::user::dto::Registration;
use crate::{
    application::auth::AuthContext,
    domain::{admin::AdminService, errors::Result},
    interface::handler::CommandHandler,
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
    pub ctx: Arc<AuthContext>,
}

impl CommandHandler<Registration> for InitializeHandler {
    type Output = InitializedAdmin;
    async fn handle(&self, input: Registration) -> Result<InitializedAdmin> {
        let input = self.ctx.prepare_registration(input).await?;
        let tx = self.ctx.tx.begin().await?;
        let user = AdminService {
            user_repo: tx.users().as_ref(),
            admin_repo: tx.admins().as_ref(),
        }
        .initialize(input)
        .await?;
        tx.commit().await?;
        tracing::info!(user_id = %user.id, "Administrator initialized");
        Ok(InitializedAdmin { user_id: user.id })
    }
}
