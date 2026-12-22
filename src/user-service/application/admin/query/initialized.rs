use crate::{
    domain::errors::Result,
    interface::{handler::QueryHandler, reader::admin::AdminReader},
};
use serde::Serialize;
use std::sync::Arc;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct Initialized {
    pub initialized: bool,
}

pub struct InitializedHandler {
    pub admin_reader: Arc<dyn AdminReader>,
}

impl QueryHandler<()> for InitializedHandler {
    type Output = Initialized;
    async fn handle(&self, (): ()) -> Result<Initialized> {
        Ok(Initialized {
            initialized: self.admin_reader.initialized().await?,
        })
    }
}
