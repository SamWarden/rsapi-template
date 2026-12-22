use crate::{
    application::{
        access_control::{require_active_user, require_admin},
        auth::Identity,
    },
    domain::{
        errors::{Error, Result},
        user::Status,
    },
    interface::gateway::user::UserGateway,
};
use std::sync::Arc;
use uuid::Uuid;

pub struct UserAccessControl {
    pub user_gateway: Arc<dyn UserGateway>,
}

impl UserAccessControl {
    pub async fn ensure_can_read_users(&self, identity: Option<Identity>) -> Result<()> {
        require_admin(self.user_gateway.as_ref(), identity).await?;
        Ok(())
    }

    pub async fn ensure_can_read_user(&self, identity: Option<Identity>) -> Result<()> {
        require_admin(self.user_gateway.as_ref(), identity).await?;
        Ok(())
    }

    pub async fn ensure_can_read_own_profile(&self, identity: Option<Identity>) -> Result<Uuid> {
        let (actor, _) = require_active_user(self.user_gateway.as_ref(), identity).await?;
        Ok(actor.user_id)
    }

    pub async fn ensure_can_change_user(
        &self,
        identity: Option<Identity>,
        target: Option<Uuid>,
    ) -> Result<Uuid> {
        let (actor, access) = require_active_user(self.user_gateway.as_ref(), identity).await?;
        // Explicit IDs are admin-only, even when the caller supplied their own ID.
        match target {
            None => Ok(actor.user_id),
            Some(id) if access.is_admin => Ok(id),
            Some(_) => Err(Error::Forbidden),
        }
    }

    pub async fn ensure_can_change_user_status(
        &self,
        identity: Option<Identity>,
        user_id: Uuid,
        status: Status,
    ) -> Result<Uuid> {
        let actor = require_admin(self.user_gateway.as_ref(), identity).await?;
        if actor.user_id == user_id && status == Status::Inactive {
            return Err(Error::Forbidden);
        }
        Ok(actor.user_id)
    }
}
