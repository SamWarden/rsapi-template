use crate::{
    application::admin::access_control::AdminAccessControl,
    application::user::dto::{Filters, Page},
    domain::errors::{Error, Result},
    interface::{
        handler::QueryHandler, identity_provider::IdentityProvider, reader::admin::AdminReader,
        tx_manager::TxManager,
    },
};
use std::sync::Arc;

pub struct ListAdminsHandler {
    pub tx: Arc<dyn TxManager>,
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub access_control: Arc<AdminAccessControl>,
    pub admin_reader: Arc<dyn AdminReader>,
}

impl QueryHandler<Filters> for ListAdminsHandler {
    type Output = Page;
    async fn handle(&self, filters: Filters) -> Result<Page> {
        self.tx
            .read_only(async {
                let identity = self
                    .identity_provider
                    .get_identity()?
                    .ok_or(Error::Unauthorized)?;
                self.access_control.ensure_can_read_admins(identity).await?;
                filters.validate_pagination()?;
                self.admin_reader.list(filters).await
            })
            .await
    }
}
