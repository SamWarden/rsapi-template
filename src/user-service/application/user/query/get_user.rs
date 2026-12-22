use crate::application::{QueryHandler, user::UserContext};
use crate::domain::{errors::Result, user::User};
use std::sync::Arc;
use uuid::Uuid;

pub struct GetUser(pub Option<Uuid>);

pub struct GetUserHandler {
    pub ctx: Arc<UserContext>,
}

impl QueryHandler<(&str, GetUser)> for GetUserHandler {
    type Output = User;
    async fn handle(&self, (token, GetUser(target)): (&str, GetUser)) -> Result<User> {
        let id = self.ctx.identity.current(token).await?.user_id(target)?;
        self.ctx.tx.reader().get(id).await
    }
}
