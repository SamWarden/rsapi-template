use super::common::list_profiles;
use crate::{
    application::user::dto::{Filters, Page},
    domain::errors::Result,
    infra::db::{
        ReadConnection,
        schema::{admin, user},
    },
    interface::reader::admin::AdminReader,
};
use async_trait::async_trait;
use sea_orm::{EntityTrait, JoinType, QuerySelect, RelationTrait, SelectExt};
use std::sync::Arc;

pub struct SeaOrmAdminReader {
    pub db: Arc<ReadConnection>,
}

#[async_trait]
impl AdminReader for SeaOrmAdminReader {
    async fn initialized(&self) -> Result<bool> {
        Ok(admin::Entity::find().exists(self.db.as_ref()).await?)
    }

    async fn list(&self, filters: Filters) -> Result<Page> {
        let admins =
            user::Entity::find().join_rev(JoinType::InnerJoin, admin::Relation::User.def());
        list_profiles(self.db.as_ref(), admins, filters).await
    }
}
