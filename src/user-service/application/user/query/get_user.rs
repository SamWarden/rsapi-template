use crate::application::user::UserContext;
use crate::domain::{errors::Result, user::User};
use crate::interface::handler::QueryHandler;
use std::sync::Arc;
use uuid::Uuid;

pub struct GetUser {
    pub target: Option<Uuid>,
}

pub struct GetUserHandler {
    pub ctx: Arc<UserContext>,
}

impl QueryHandler<(&str, GetUser)> for GetUserHandler {
    type Output = User;
    async fn handle(&self, (token, query): (&str, GetUser)) -> Result<User> {
        let id = self
            .ctx
            .identity
            .current(token)
            .await?
            .user_id(query.target)?;
        self.ctx.tx.reader().get(id).await
    }
}
