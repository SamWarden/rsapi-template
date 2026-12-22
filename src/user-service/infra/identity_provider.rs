use crate::{
    application::{access_control::Principal, auth::Identity},
    domain::errors::{Error, Result},
    interface::{
        identity_provider::IdentityProvider, jwt_manager::JwtManager,
        reader::session::SessionReader,
    },
};
use async_trait::async_trait;
use secrecy::{ExposeSecret, SecretString};
use std::sync::Arc;

pub struct JwtIdentityProvider {
    pub jwt: Arc<dyn JwtManager>,
    pub session_reader: Arc<dyn SessionReader>,
    pub access_token: Option<SecretString>,
}

#[async_trait]
impl IdentityProvider for JwtIdentityProvider {
    async fn current(&self) -> Result<Principal> {
        let identity = self.token_identity()?.ok_or(Error::Unauthorized)?;
        self.session_reader.authenticate(identity).await
    }

    fn session_to_revoke(&self) -> Result<Option<Identity>> {
        self.token_identity()
    }
}

impl JwtIdentityProvider {
    fn token_identity(&self) -> Result<Option<Identity>> {
        self.access_token
            .as_ref()
            .map(|token| self.jwt.access(token.expose_secret()))
            .transpose()
    }
}
