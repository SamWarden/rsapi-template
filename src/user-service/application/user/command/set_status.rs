use crate::application::{CommandHandler, user::UserContext};
use crate::domain::{
    errors::{Error, Result},
    user::{Status, UserService},
};
use std::sync::Arc;
use uuid::Uuid;

pub struct SetStatus(pub Uuid, pub Status);

pub struct SetStatusHandler {
    pub ctx: Arc<UserContext>,
}

impl CommandHandler<(&str, SetStatus)> for SetStatusHandler {
    type Output = ();
    async fn handle(&self, (token, SetStatus(id, status)): (&str, SetStatus)) -> Result<()> {
        let actor = self.ctx.identity.current(token).await?;
        actor.require_admin()?;
        if actor.identity.user_id == id && status == Status::Inactive {
            return Err(Error::Forbidden);
        }
        let tx = self.ctx.tx.begin().await?;
        UserService(&*tx.users()).set_status(id, status).await?;
        if status == Status::Inactive {
            tx.sessions().revoke_all(id).await?;
        }
        tx.commit().await?;
        tracing::info!(%id, actor = %actor.identity.user_id, active = status == Status::Active, "Status changed");
        Ok(())
    }
}
