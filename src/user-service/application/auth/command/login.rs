use crate::{
    application::auth::{AuthResult, AuthService},
    domain::errors::Result,
    interface::{handler::CommandHandler, tx_manager::TxManager},
};
use serde::Deserialize;
use std::sync::Arc;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Login {
    pub email: String,
    #[schema(write_only)]
    pub password: String,
}

pub struct LoginHandler {
    pub tx: Arc<dyn TxManager>,
    pub auth_service: Arc<AuthService>,
}

impl CommandHandler<Login> for LoginHandler {
    type Output = AuthResult;
    async fn handle(&self, input: Login) -> Result<AuthResult> {
        let result = self
            .tx
            .read_write(self.auth_service.login(&input.email, input.password))
            .await?;
        tracing::info!(id = %result.identity.user_id, "Signed in");
        Ok(result)
    }
}
