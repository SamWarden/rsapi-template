use crate::application::user::dto::Registration;
use crate::{
    application::{
        CommandHandler,
        auth::{AuthContext, AuthResult},
    },
    domain::{errors::Result, user::UserService},
};
use std::sync::Arc;

pub struct CreateUserHandler {
    pub ctx: Arc<AuthContext>,
}

impl CommandHandler<Registration> for CreateUserHandler {
    type Output = AuthResult;
    async fn handle(&self, input: Registration) -> Result<AuthResult> {
        let input = self.ctx.prepare_registration(input).await?;
        let tx = self.ctx.tx.begin().await?;
        let user = UserService {
            user_repo: tx.users().as_ref(),
        }
        .create(input)
        .await?;
        let auth = self.ctx.start_session(&*tx, user.id).await?;
        tx.commit().await?;
        tracing::info!(user_id = %user.id, "User registered");
        Ok(auth)
    }
}
