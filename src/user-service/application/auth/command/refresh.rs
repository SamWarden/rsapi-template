use crate::{
    application::auth::AuthResult,
    domain::{errors::Result, user::UserService},
    interface::{
        handler::CommandHandler, jwt_manager::JwtManager, repo::session::SessionRepo,
        tx_manager::TxManager,
    },
};
use std::sync::Arc;

pub struct RefreshHandler {
    pub tx: Arc<dyn TxManager>,
    pub user_service: Arc<UserService>,
    pub jwt: Arc<dyn JwtManager>,
    pub session_repo: Arc<dyn SessionRepo>,
}

impl CommandHandler<&str> for RefreshHandler {
    type Output = AuthResult;
    async fn handle(&self, token: &str) -> Result<AuthResult> {
        self.tx
            .read_write(async {
                let identity = self.jwt.refresh(token)?;
                self.user_service.require_active(identity.user_id).await?;
                let (tokens, session) = self.jwt.issue(identity)?;
                self.session_repo
                    .rotate(session, self.jwt.fingerprint(token))
                    .await?;
                Ok(tokens)
            })
            .await
    }
}
