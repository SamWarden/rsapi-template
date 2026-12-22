use crate::{
    application::user::access_control::UserAccessControl,
    domain::{
        errors::Result,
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
    pub access_control: Arc<UserAccessControl>,
    pub user_service: Arc<UserService>,
    pub session_repo: Arc<dyn SessionRepo>,
}

impl CommandHandler<SetStatus> for SetStatusHandler {
    type Output = ();
    async fn handle(&self, command: SetStatus) -> Result<()> {
        let SetStatus { user_id, status } = command;
        let identity = self.identity_provider.get_identity()?;
        let actor_id = self
            .access_control
            .ensure_can_change_user_status(identity, user_id, status)
            .await?;
        self.tx.begin().await?;
        self.user_service.set_status(user_id, status).await?;
        if status == Status::Inactive {
            self.session_repo.revoke_all(user_id).await?;
        }
        self.tx.commit().await?;
        tracing::info!(%user_id, actor = %actor_id, active = status == Status::Active, "Status changed");
        Ok(())
    }
}
