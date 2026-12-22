use crate::{
    application::user::dto::{Filters, Page},
    domain::errors::{Error, Result},
    interface::{
        handler::QueryHandler, identity_provider::IdentityProvider, reader::user::UserReader,
    },
};
use std::sync::Arc;

pub struct ListUsers {
    pub admins_only: bool,
    pub filters: Filters,
}

pub struct ListUsersHandler {
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub user_reader: Arc<dyn UserReader>,
}

impl QueryHandler<(&str, ListUsers)> for ListUsersHandler {
    type Output = Page;
    async fn handle(&self, (token, query): (&str, ListUsers)) -> Result<Page> {
        self.identity_provider
            .current(token)
            .await?
            .require_admin()?;
        if !(1..=100).contains(&query.filters.limit) || query.filters.offset > i64::MAX as u64 {
            return Err(Error::InvalidPagination);
        }
        self.user_reader.list(query).await
    }
}
