use crate::{
    application::user::dto::{Filters, Page},
    domain::errors::Result,
};
use async_trait::async_trait;

#[async_trait]
pub trait AdminReader: Send + Sync {
    async fn initialized(&self) -> Result<bool>;
    async fn list(&self, filters: Filters) -> Result<Page>;
}
