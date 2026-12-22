use crate::application::{CommandHandler, user::UserContext};
use crate::domain::{
    errors::Result,
    user::{ProfileUpdate, User, UserService},
};
use std::sync::Arc;
use uuid::Uuid;

pub struct UpdateUser(pub Option<Uuid>, pub ProfileUpdate);

pub struct UpdateUserHandler {
    pub ctx: Arc<UserContext>,
}

impl CommandHandler<(&str, UpdateUser)> for UpdateUserHandler {
    type Output = User;
    async fn handle(&self, (token, UpdateUser(target, input)): (&str, UpdateUser)) -> Result<User> {
        let id = self.ctx.identity.current(token).await?.user_id(target)?;
        let tx = self.ctx.tx.begin().await?;
        let user = UserService(&*tx.users()).update(id, input).await?;
        tx.commit().await?;
        tracing::info!(%id, "Profile updated");
        Ok(user)
    }
}
