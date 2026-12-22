use crate::{
    application::auth::AuthContext, domain::errors::Result, interface::handler::CommandHandler,
};
use std::sync::Arc;

pub struct LogoutHandler {
    pub ctx: Arc<AuthContext>,
}

impl CommandHandler<&str> for LogoutHandler {
    type Output = ();
    async fn handle(&self, token: &str) -> Result<()> {
        if token.is_empty() {
            return Ok(());
        }
        let identity = self.ctx.jwt.access(token)?;
        let tx = self.ctx.tx.begin().await?;
        tx.sessions()
            .revoke(identity.session_id, identity.user_id)
            .await?;
        tx.commit().await?;
        tracing::info!(user_id = %identity.user_id, "Signed out");
        Ok(())
    }
}
