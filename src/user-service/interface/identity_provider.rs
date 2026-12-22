use crate::{application::access_control::Principal, domain::errors::Result};
use async_trait::async_trait;

#[async_trait]
pub trait IdentityProvider: Send + Sync {
    async fn current(&self, access_token: &str) -> Result<Principal>;
}
