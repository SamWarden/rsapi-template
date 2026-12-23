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
        let Some(identity) = self.identity_provider.get_identity()? else {
            return Ok(());
        };

        self.tx
            .read_write(
                self.session_repo
                    .revoke(identity.session_id, identity.user_id),
            )
            .await?;
        tracing::info!(user_id = %identity.user_id, "Signed out");
        Ok(())
    }
}
