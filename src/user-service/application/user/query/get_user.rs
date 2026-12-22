use crate::{
    application::user::access_control::UserAccessControl,
    domain::{errors::Result, user::User},
    interface::{
        handler::QueryHandler, identity_provider::IdentityProvider, reader::user::UserReader,
    },
};
use std::sync::Arc;
use uuid::Uuid;

pub struct GetUser {
    pub target: Option<Uuid>,
}

pub struct GetUserHandler {
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub access_control: Arc<UserAccessControl>,
    pub user_reader: Arc<dyn UserReader>,
}

impl QueryHandler<GetUser> for GetUserHandler {
    type Output = User;
    async fn handle(&self, query: GetUser) -> Result<User> {
        let identity = self.identity_provider.get_identity()?;
        let id = self
            .access_control
            .ensure_can_read_user(identity, query.target)
            .await?;
        self.user_reader.get(id).await
    }
}
