use async_trait::async_trait;
use uuid::Uuid;

use super::auth::Identity;
use crate::domain::errors::{Error, Result};

pub struct Principal {
    pub identity: Identity,
    pub is_admin: bool,
}

impl Principal {
    pub fn require_admin(&self) -> Result<()> {
        if self.is_admin {
            Ok(())
        } else {
            Err(Error::Forbidden)
        }
    }

    pub fn user_id(&self, target: Option<Uuid>) -> Result<Uuid> {
        match target {
            None => Ok(self.identity.user_id),
            Some(id) => {
                self.require_admin()?;
                Ok(id)
            }
        }
    }
}

#[async_trait]
pub trait IdentityProvider: Send + Sync {
    async fn current(&self, access_token: &str) -> Result<Principal>;
}
