use crate::{
    application::access_control::Principal,
    domain::errors::Result,
    interface::{
        identity_provider::IdentityProvider, jwt_manager::JwtManager, tx_manager::Transactions,
    },
};
use async_trait::async_trait;
use std::sync::Arc;

pub struct JwtIdentityProvider {
    pub jwt: Arc<Box<dyn JwtManager>>,
    pub tx: Transactions,
}

#[async_trait]
impl IdentityProvider for JwtIdentityProvider {
    async fn current(&self, access_token: &str) -> Result<Principal> {
        let identity = self.jwt.access(access_token)?;
        let is_admin = self.tx.reader().authenticate(identity).await?;
        Ok(Principal { identity, is_admin })
    }
}
