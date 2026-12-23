use crate::{
    application::user::access_control::UserAccessControl,
    application::user::dto::{Filters, Page},
    domain::errors::{Error, Result},
    interface::{
        handler::QueryHandler, identity_provider::IdentityProvider, reader::user::UserReader,
        tx_manager::TxManager,
    },
};
use std::sync::Arc;

pub struct ListUsersHandler {
    pub tx: Arc<dyn TxManager>,
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub access_control: Arc<UserAccessControl>,
    pub user_reader: Arc<dyn UserReader>,
}

impl QueryHandler<Filters> for ListUsersHandler {
    type Output = Page;
    async fn handle(&self, filters: Filters) -> Result<Page> {
        self.tx
            .read_only(async {
                let identity = self
                    .identity_provider
                    .get_identity()?
                    .ok_or(Error::Unauthorized)?;
                self.access_control.ensure_can_read_users(identity).await?;
                filters.validate_pagination()?;
                self.user_reader.list(filters).await
            })
            .await
    }
}
