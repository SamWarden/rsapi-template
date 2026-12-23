use crate::{
    application::auth::Identity,
    domain::errors::Result,
    interface::{identity_provider::IdentityProvider, jwt_manager::JwtManager},
};
use secrecy::{ExposeSecret, SecretString};
use std::sync::Arc;

pub struct JwtIdentityProvider {
    pub jwt: Arc<dyn JwtManager>,
    pub access_token: Option<SecretString>,
}

impl IdentityProvider for JwtIdentityProvider {
    fn get_identity(&self) -> Result<Option<Identity>> {
        self.access_token
            .as_ref()
            .map(|token| self.jwt.access(token.expose_secret()))
            .transpose()
    }
}
