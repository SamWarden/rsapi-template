use crate::{application::access_control::Principal, domain::errors::Result};
use uuid::Uuid;

pub struct UserAccessControl;

impl UserAccessControl {
    pub fn ensure_can_change_user(&self, actor: &Principal, user_id: Uuid) -> Result<()> {
        if actor.identity.user_id != user_id {
            actor.require_admin()?;
        }
        Ok(())
    }
}
