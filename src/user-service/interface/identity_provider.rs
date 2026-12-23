use crate::{application::auth::Identity, domain::errors::Result};

pub trait IdentityProvider: Send + Sync {
    fn get_identity(&self) -> Result<Option<Identity>>;
}
