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

impl QueryHandler<Filters> for ListAdminsHandler {
    type Output = Page;
    async fn handle(&self, filters: Filters) -> Result<Page> {
        self.identity_provider.require_admin().await?;
        filters.validate_pagination()?;
        self.admin_reader.list(filters).await
    }
}
