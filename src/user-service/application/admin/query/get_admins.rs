use crate::{
    application::user::dto::{Filters, Page},
    domain::errors::Result,
    interface::{
        handler::QueryHandler, identity_provider::IdentityProvider, reader::admin::AdminReader,
    },
};
use std::sync::Arc;

pub struct ListAdminsHandler {
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub admin_reader: Arc<dyn AdminReader>,
}

impl QueryHandler<(&str, Filters)> for ListAdminsHandler {
    type Output = Page;
    async fn handle(&self, (token, filters): (&str, Filters)) -> Result<Page> {
        self.identity_provider
            .current(token)
            .await?
            .require_admin()?;
        filters.validate_pagination()?;
        self.admin_reader.list(filters).await
    }
}
