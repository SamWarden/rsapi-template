use crate::{
    application::{access_control::Principal, auth::Identity},
    domain::errors::Result,
};
use async_trait::async_trait;

#[async_trait]
pub trait SessionReader: Send + Sync {
    async fn authenticate(&self, identity: Identity) -> Result<Principal>;
}
