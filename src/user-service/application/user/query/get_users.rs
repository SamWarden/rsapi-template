use crate::application::user::UserContext;
use crate::interface::handler::QueryHandler;
use crate::{
    application::user::dto::{Filters, Page},
    domain::errors::{Error, Result},
};
use std::sync::Arc;

pub struct ListUsers {
    pub admins_only: bool,
    pub filters: Filters,
}

pub struct ListUsersHandler {
    pub ctx: Arc<UserContext>,
}

impl QueryHandler<(&str, ListUsers)> for ListUsersHandler {
    type Output = Page;
    async fn handle(&self, (token, query): (&str, ListUsers)) -> Result<Page> {
        self.ctx.identity.current(token).await?.require_admin()?;
        if !(1..=100).contains(&query.filters.limit) || query.filters.offset > i64::MAX as u64 {
            return Err(Error::InvalidPagination);
        }
        self.ctx.tx.reader().list(query).await
    }
}
