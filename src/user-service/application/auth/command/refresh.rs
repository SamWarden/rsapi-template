use crate::{
    application::auth::{AuthResult, AuthService},
    domain::errors::Result,
    interface::{handler::CommandHandler, tx_manager::TxManager},
};
use std::sync::Arc;

pub struct RefreshHandler {
    pub tx: Arc<dyn TxManager>,
    pub auth_service: Arc<AuthService>,
}

impl CommandHandler<&str> for RefreshHandler {
    type Output = AuthResult;
    async fn handle(&self, token: &str) -> Result<AuthResult> {
        let auth = self.tx.read_write(self.auth_service.refresh(token)).await?;
        tracing::info!(user_id = %auth.identity.user_id, "Session refreshed");
        Ok(auth)
    }
}
