use crate::{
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
    pub user_reader: Arc<dyn UserReader>,
}

impl QueryHandler<GetUser> for GetUserHandler {
    type Output = User;
    async fn handle(&self, query: GetUser) -> Result<User> {
        let id = self.identity_provider.user_id(query.target).await?;
        self.user_reader.get(id).await
    }
}
