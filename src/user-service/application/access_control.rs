use super::auth::Identity;
use crate::{
    domain::errors::{Error, Result},
    interface::gateway::user::{UserAccess, UserGateway},
};

pub(super) async fn require_active_user(
    gateway: &dyn UserGateway,
    identity: Identity,
) -> Result<UserAccess> {
    gateway
        .get_access(identity)
        .await?
        .ok_or(Error::Unauthorized)
}

pub(super) async fn require_admin(
    gateway: &dyn UserGateway,
    identity: Option<Identity>,
) -> Result<Identity> {
    let identity = identity.ok_or(Error::Unauthorized)?;
    let access = require_active_user(gateway, identity).await?;
    if !access.is_admin {
        return Err(Error::Forbidden);
    }
    Ok(identity)
}
