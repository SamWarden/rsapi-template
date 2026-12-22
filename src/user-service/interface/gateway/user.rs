use crate::{application::auth::Identity, domain::errors::Result};
use async_trait::async_trait;

pub struct UserAccess {
    pub is_admin: bool,
}

#[async_trait]
pub trait UserGateway: Send + Sync {
    /// Returns None unless the session belongs to an active user and is still valid.
    async fn get_access(&self, identity: Identity) -> Result<Option<UserAccess>>;
}
