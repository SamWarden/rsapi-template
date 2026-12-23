use crate::{
    domain::errors::Result,
    interface::{
        handler::CommandHandler, identity_provider::IdentityProvider, repo::session::SessionRepo,
        tx_manager::TxManager,
    },
};
use std::sync::Arc;

pub struct LogoutHandler {
    pub tx: Arc<dyn TxManager>,
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub session_repo: Arc<dyn SessionRepo>,
}

impl CommandHandler<()> for LogoutHandler {
    type Output = ();
    async fn handle(&self, _: ()) -> Result<()> {
        let identity = self
            .tx
            .read_write(async {
                let Some(identity) = self.identity_provider.get_identity()? else {
                    return Ok(None);
                };
                self.session_repo
                    .revoke(identity.session_id, identity.user_id)
                    .await?;
                Ok(Some(identity))
            })
            .await?;
        if let Some(identity) = identity {
            tracing::info!(user_id = %identity.user_id, "Signed out");
        }
        Ok(())
    }
}
