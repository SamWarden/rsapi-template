use crate::{
    application::{
        access_control::{require_active_user, require_admin},
        auth::Identity,
    },
    domain::errors::{Error, Result},
    interface::gateway::user::UserGateway,
};
use std::sync::Arc;
use uuid::Uuid;

pub struct UserAccessControl {
    pub user_gateway: Arc<dyn UserGateway>,
}

impl UserAccessControl {
    pub async fn ensure_can_create_user(&self, identity: Identity) -> Result<()> {
        require_admin(self.user_gateway.as_ref(), identity).await
    }

    pub async fn ensure_can_read_users(&self, identity: Identity) -> Result<()> {
        require_admin(self.user_gateway.as_ref(), identity).await
    }

    pub async fn ensure_can_read_user(&self, identity: Identity) -> Result<()> {
        require_admin(self.user_gateway.as_ref(), identity).await
    }

    pub async fn ensure_can_read_own_profile(&self, identity: Identity) -> Result<()> {
        require_active_user(self.user_gateway.as_ref(), identity).await?;
        Ok(())
    }

    pub async fn ensure_can_change_user(&self, identity: Identity, user_id: Uuid) -> Result<()> {
        let access = require_active_user(self.user_gateway.as_ref(), identity).await?;
        if access.is_admin || identity.user_id == user_id {
            return Ok(());
        }
        Err(Error::Forbidden)
    }

    pub async fn ensure_can_activate_user(&self, identity: Identity) -> Result<()> {
        require_admin(self.user_gateway.as_ref(), identity).await
    }

    pub async fn ensure_can_deactivate_user(
        &self,
        identity: Identity,
        user_id: Uuid,
    ) -> Result<()> {
        require_admin(self.user_gateway.as_ref(), identity).await?;
        if identity.user_id == user_id {
            return Err(Error::Forbidden);
        }
        Ok(())
    }
}
