use crate::{
    application::user::dto::{Filters, Page},
    domain::errors::Result,
    interface::{
        handler::QueryHandler, identity_provider::IdentityProvider, reader::user::UserReader,
    },
};
use std::sync::Arc;

pub struct ListUsersHandler {
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub user_reader: Arc<dyn UserReader>,
}

impl QueryHandler<(&str, Filters)> for ListUsersHandler {
    type Output = Page;
    async fn handle(&self, (token, filters): (&str, Filters)) -> Result<Page> {
        self.identity_provider
            .current(token)
            .await?
            .require_admin()?;
        filters.validate_pagination()?;
        self.user_reader.list(filters).await
    }
}
