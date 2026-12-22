use crate::application::user::UserContext;
use crate::domain::{
    errors::Result,
    user::{ProfileUpdate, User, UserService},
};
use crate::interface::handler::CommandHandler;
use std::sync::Arc;
use uuid::Uuid;

pub struct UpdateUser {
    pub target: Option<Uuid>,
    pub profile: ProfileUpdate,
}

pub struct UpdateUserHandler {
    pub ctx: Arc<UserContext>,
}

impl CommandHandler<(&str, UpdateUser)> for UpdateUserHandler {
    type Output = User;
    async fn handle(&self, (token, command): (&str, UpdateUser)) -> Result<User> {
        let id = self
            .ctx
            .identity
            .current(token)
            .await?
            .user_id(command.target)?;
        let tx = self.ctx.tx.begin().await?;
        let user = UserService {
            user_repo: tx.users().as_ref(),
        }
        .update(id, command.profile)
        .await?;
        tx.commit().await?;
        tracing::info!(%id, "Profile updated");
        Ok(user)
    }
}
