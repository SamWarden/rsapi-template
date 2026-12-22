use crate::{
    application::{access_control::Principal, auth::Identity},
    domain::errors::Result,
};
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait IdentityProvider: Send + Sync {
    async fn current(&self) -> Result<Principal>;

    async fn user_id(&self, target: Option<Uuid>) -> Result<Uuid> {
        self.current().await?.user_id(target)
    }

    async fn require_admin(&self) -> Result<Identity> {
        let actor = self.current().await?;
        actor.require_admin()?;
        Ok(actor.identity)
    }

    /// Logout can revoke a session even if it is no longer active.
    fn session_to_revoke(&self) -> Result<Option<Identity>>;
}
