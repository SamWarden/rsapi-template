use crate::{
    application::user::access_control::UserAccessControl,
    domain::{errors::Result, user::User},
    interface::{
        handler::QueryHandler, identity_provider::IdentityProvider, reader::user::UserReader,
    },
};
use std::sync::Arc;

pub struct GetUserMe;

pub struct GetUserMeHandler {
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub access_control: Arc<UserAccessControl>,
    pub user_reader: Arc<dyn UserReader>,
}

impl QueryHandler<GetUserMe> for GetUserMeHandler {
    type Output = User;

    async fn handle(&self, _: GetUserMe) -> Result<User> {
        let identity = self.identity_provider.get_identity()?;
        let user_id = self
            .access_control
            .ensure_can_read_own_profile(identity)
            .await?;
        self.user_reader.get(user_id).await
    }
}
