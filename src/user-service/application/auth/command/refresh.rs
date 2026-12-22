use crate::{
    application::{
        CommandHandler,
        auth::{AuthContext, AuthResult},
    },
    domain::errors::Result,
};
use std::sync::Arc;

pub struct RefreshHandler {
    pub ctx: Arc<AuthContext>,
}

impl CommandHandler<&str> for RefreshHandler {
    type Output = AuthResult;
    async fn handle(&self, token: &str) -> Result<AuthResult> {
        let identity = self.ctx.jwt.refresh(token)?;
        let tx = self.ctx.tx.begin().await?;
        self.ctx.require_active(&*tx, identity.user_id).await?;
        let (tokens, session) = self.ctx.jwt.issue(identity)?;
        tx.sessions()
            .rotate(session, self.ctx.jwt.fingerprint(token))
            .await?;
        tx.commit().await?;
        Ok(tokens)
    }
}
