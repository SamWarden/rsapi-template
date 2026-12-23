use super::common::list_profiles;
use crate::{
    application::user::dto::{Filters, Page},
    domain::{
        errors::{Error, Result},
        user::User,
    },
    infra::db::{
        ReadConnection,
        schema::user::{Column, Entity, Profile},
    },
    interface::reader::user::UserReader,
};
use async_trait::async_trait;
use sea_orm::{
    ColumnTrait, EntityTrait, QueryFilter, QuerySelect,
    sea_query::{ExprTrait, Func},
};
use std::sync::Arc;
use uuid::Uuid;

pub struct SeaOrmUserReader {
    pub db: Arc<ReadConnection>,
}

impl SeaOrmUserReader {
    pub(crate) async fn check_ready(&self) -> Result<()> {
        Entity::find()
            .select_only()
            .column(Column::Id)
            .into_tuple::<Uuid>()
            .one(self.db.as_ref())
            .await?;
        Ok(())
    }
}

#[async_trait]
impl UserReader for SeaOrmUserReader {
    async fn credentials(&self, email: &str) -> Result<(Uuid, String)> {
        Entity::find()
            .select_only()
            .columns([Column::Id, Column::PasswordHash])
            .filter(Func::lower(Column::Email.into_expr()).eq(Func::lower(email)))
            .into_tuple::<(Uuid, String)>()
            .one(self.db.as_ref())
            .await?
            .ok_or(Error::InvalidCredentials)
    }

    async fn get(&self, id: Uuid) -> Result<User> {
        Entity::find_by_id(id)
            .into_partial_model::<Profile>()
            .one(self.db.as_ref())
            .await?
            .ok_or(Error::UserNotFound)?
            .try_into()
    }

    async fn list(&self, filters: Filters) -> Result<Page> {
        list_profiles(self.db.as_ref(), Entity::find(), filters).await
    }
}
