use crate::{
    domain::{
        errors::{Error, Result},
        user::{Status, UserService},
    },
    interface::{
        handler::CommandHandler, identity_provider::IdentityProvider, repo::session::SessionRepo,
        tx_manager::TxManager,
    },
};
use std::sync::Arc;
use uuid::Uuid;

pub struct SetStatus {
    pub user_id: Uuid,
    pub status: Status,
}

pub struct SetStatusHandler {
    pub tx: Arc<dyn TxManager>,
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub user_service: Arc<UserService>,
    pub session_repo: Arc<dyn SessionRepo>,
}

impl CommandHandler<(&str, SetStatus)> for SetStatusHandler {
    type Output = ();
    async fn handle(&self, (token, command): (&str, SetStatus)) -> Result<()> {
        let SetStatus { user_id, status } = command;
        let actor = self.identity_provider.current(token).await?;
        actor.require_admin()?;
        if actor.identity.user_id == user_id && status == Status::Inactive {
            return Err(Error::Forbidden);
        }
        self.tx.begin().await?;
        self.user_service.set_status(user_id, status).await?;
        if status == Status::Inactive {
            self.session_repo.revoke_all(user_id).await?;
        }
        self.tx.commit().await?;
        tracing::info!(%user_id, actor = %actor.identity.user_id, active = status == Status::Active, "Status changed");
        Ok(())
    }
}
