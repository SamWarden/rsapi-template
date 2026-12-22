use crate::{
    domain::errors::Result,
    interface::{handler::QueryHandler, tx_manager::Transactions},
};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct Initialized {
    pub initialized: bool,
}

pub struct InitializedHandler {
    pub tx: Transactions,
}

impl QueryHandler<()> for InitializedHandler {
    type Output = Initialized;
    async fn handle(&self, (): ()) -> Result<Initialized> {
        Ok(Initialized {
            initialized: self.tx.reader().initialized().await?,
        })
    }
}
