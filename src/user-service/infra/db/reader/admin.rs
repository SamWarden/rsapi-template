use super::common::list_profiles;
use crate::{
    application::user::dto::{Filters, Page},
    domain::errors::Result,
    infra::db::{ReadConnection, schema::user::Entity},
    interface::reader::admin::AdminReader,
};
use async_trait::async_trait;
use sea_orm::{ConnectionTrait, EntityTrait, QueryFilter, raw_sql, sea_query::Expr};
use std::sync::Arc;

pub struct SeaOrmAdminReader {
    pub db: Arc<ReadConnection>,
}

#[async_trait]
impl AdminReader for SeaOrmAdminReader {
    async fn initialized(&self) -> Result<bool> {
        Ok(self
            .db
            .query_one_raw(raw_sql!(Postgres, "SELECT 1 FROM admins LIMIT 1"))
            .await?
            .is_some())
    }

    async fn list(&self, filters: Filters) -> Result<Page> {
        let admins = Entity::find().filter(Expr::cust("users.id IN (SELECT user_id FROM admins)"));
        list_profiles(self.db.as_ref(), admins, filters).await
    }
}
