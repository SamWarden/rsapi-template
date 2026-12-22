use crate::{
    application::{access_control::require_admin, auth::Identity},
    domain::errors::Result,
    interface::gateway::user::UserGateway,
};
use std::sync::Arc;

pub struct AdminAccessControl {
    pub user_gateway: Arc<dyn UserGateway>,
}

impl AdminAccessControl {
    pub async fn ensure_can_read_admins(&self, identity: Option<Identity>) -> Result<()> {
        require_admin(self.user_gateway.as_ref(), identity).await?;
        Ok(())
    }
}
