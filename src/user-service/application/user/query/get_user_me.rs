use crate::{
    application::user::access_control::UserAccessControl,
    domain::{
        errors::{Error, Result},
        user::User,
    },
    interface::{
        handler::QueryHandler, identity_provider::IdentityProvider, reader::user::UserReader,
        tx_manager::TxManager,
    },
};
use std::sync::Arc;

pub struct GetUserMe;

pub struct GetUserMeHandler {
    pub tx: Arc<dyn TxManager>,
    pub identity_provider: Arc<dyn IdentityProvider>,
    pub access_control: Arc<UserAccessControl>,
    pub user_reader: Arc<dyn UserReader>,
}

impl QueryHandler<GetUserMe> for GetUserMeHandler {
    type Output = User;

    async fn handle(&self, _: GetUserMe) -> Result<User> {
        self.tx
            .read_only(async {
                let identity = self
                    .identity_provider
                    .get_identity()?
                    .ok_or(Error::Unauthorized)?;
                self.access_control
                    .ensure_can_read_own_profile(identity)
                    .await?;
                self.user_reader.get(identity.user_id).await
            })
            .await
    }
}
