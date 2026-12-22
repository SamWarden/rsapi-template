use crate::{
    domain::errors::Result,
    interface::{handler::QueryHandler, reader::user::UserReader},
};
use serde::Serialize;
use std::sync::Arc;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct Initialized {
    pub initialized: bool,
}

pub struct InitializedHandler {
    pub user_reader: Arc<dyn UserReader>,
}

impl QueryHandler<()> for InitializedHandler {
    type Output = Initialized;
    async fn handle(&self, (): ()) -> Result<Initialized> {
        Ok(Initialized {
            initialized: self.user_reader.initialized().await?,
        })
    }
}
