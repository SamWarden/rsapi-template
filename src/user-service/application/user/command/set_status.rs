use crate::application::user::UserContext;
use crate::domain::{
    errors::{Error, Result},
    user::{Status, UserService},
};
use crate::interface::handler::CommandHandler;
use std::sync::Arc;
use uuid::Uuid;

pub struct SetStatus {
    pub user_id: Uuid,
    pub status: Status,
}

pub struct SetStatusHandler {
    pub ctx: Arc<UserContext>,
}

impl CommandHandler<(&str, SetStatus)> for SetStatusHandler {
    type Output = ();
    async fn handle(&self, (token, command): (&str, SetStatus)) -> Result<()> {
        let SetStatus { user_id, status } = command;
        let actor = self.ctx.identity.current(token).await?;
        actor.require_admin()?;
        if actor.identity.user_id == user_id && status == Status::Inactive {
            return Err(Error::Forbidden);
        }
        let tx = self.ctx.tx.begin().await?;
        UserService {
            user_repo: tx.users().as_ref(),
        }
        .set_status(user_id, status)
        .await?;
        if status == Status::Inactive {
            tx.sessions().revoke_all(user_id).await?;
        }
        tx.commit().await?;
        tracing::info!(%user_id, actor = %actor.identity.user_id, active = status == Status::Active, "Status changed");
        Ok(())
    }
}
