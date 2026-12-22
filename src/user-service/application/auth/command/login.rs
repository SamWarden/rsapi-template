use crate::{
    application::{
        CommandHandler,
        auth::{AuthContext, AuthResult},
    },
    domain::{errors::Result, user::UserService},
};
use serde::Deserialize;
use std::sync::Arc;
use utoipa::ToSchema;

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Login {
    pub email: String,
    #[schema(write_only)]
    pub password: String,
}

pub struct LoginHandler {
    pub ctx: Arc<AuthContext>,
}

impl CommandHandler<Login> for LoginHandler {
    type Output = AuthResult;
    async fn handle(&self, input: Login) -> Result<AuthResult> {
        let email = UserService::email(&input.email)?;
        let (id, hash) = self.ctx.tx.reader().credentials(&email).await?;
        self.ctx.passwords.verify(input.password, hash).await?;
        let tx = self.ctx.tx.begin().await?;
        self.ctx.require_active(&*tx, id).await?;
        let result = self.ctx.start_session(&*tx, id).await?;
        tx.commit().await?;
        tracing::info!(%id, "Signed in");
        Ok(result)
    }
}
