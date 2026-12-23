use crate::{
    application::auth::{AuthResult, start_session},
    domain::{errors::Result, user::UserService},
    interface::{
        handler::CommandHandler, jwt_manager::JwtManager, password_hasher::PasswordHasher,
        reader::user::UserReader, repo::session::SessionRepo, tx_manager::TxManager,
    },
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
    pub tx: Arc<dyn TxManager>,
    pub user_reader: Arc<dyn UserReader>,
    pub password_hasher: Arc<dyn PasswordHasher>,
    pub user_service: Arc<UserService>,
    pub jwt: Arc<dyn JwtManager>,
    pub session_repo: Arc<dyn SessionRepo>,
}

impl CommandHandler<Login> for LoginHandler {
    type Output = AuthResult;
    async fn handle(&self, input: Login) -> Result<AuthResult> {
        let result = self
            .tx
            .read_write(async {
                let email = UserService::email(&input.email)?;
                let (id, hash) = self.user_reader.credentials(&email).await?;
                self.password_hasher.verify(input.password, hash).await?;
                self.user_service.require_active(id).await?;
                start_session(id, self.jwt.as_ref(), self.session_repo.as_ref()).await
            })
            .await?;
        tracing::info!(id = %result.identity.user_id, "Signed in");
        Ok(result)
    }
}
