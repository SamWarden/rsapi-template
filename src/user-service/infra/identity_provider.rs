use crate::{
    application::access_control::Principal,
    domain::errors::Result,
    interface::{
        identity_provider::IdentityProvider, jwt_manager::JwtManager,
        reader::session::SessionReader,
    },
};
use async_trait::async_trait;
use std::sync::Arc;

pub struct JwtIdentityProvider {
    pub jwt: Arc<dyn JwtManager>,
    pub session_reader: Arc<dyn SessionReader>,
}

#[async_trait]
impl IdentityProvider for JwtIdentityProvider {
    async fn current(&self, access_token: &str) -> Result<Principal> {
        let identity = self.jwt.access(access_token)?;
        self.session_reader.authenticate(identity).await
    }
}
