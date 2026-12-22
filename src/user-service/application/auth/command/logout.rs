use crate::{
    domain::errors::Result,
    interface::{
        handler::CommandHandler, jwt_manager::JwtManager, repo::session::SessionRepo,
        tx_manager::TxManager,
    },
};
use std::sync::Arc;

pub struct LogoutHandler {
    pub tx: Arc<dyn TxManager>,
    pub jwt: Arc<dyn JwtManager>,
    pub session_repo: Arc<dyn SessionRepo>,
}

impl CommandHandler<&str> for LogoutHandler {
    type Output = ();
    async fn handle(&self, token: &str) -> Result<()> {
        if token.is_empty() {
            return Ok(());
        }
        let identity = self.jwt.access(token)?;
        self.tx.begin().await?;
        self.session_repo
            .revoke(identity.session_id, identity.user_id)
            .await?;
        self.tx.commit().await?;
        tracing::info!(user_id = %identity.user_id, "Signed out");
        Ok(())
    }
}
