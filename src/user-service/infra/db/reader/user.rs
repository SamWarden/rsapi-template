use super::common::list_profiles;
use crate::{
    application::user::dto::{Filters, Page},
    domain::{
        errors::{Error, Result},
        user::User,
    },
    infra::db::{ReadConnection, schema::user::Entity},
    interface::reader::user::UserReader,
};
use async_trait::async_trait;
use sea_orm::{ConnectionTrait, EntityTrait, raw_sql};
use std::sync::Arc;
use uuid::Uuid;

pub struct SeaOrmUserReader {
    pub db: Arc<ReadConnection>,
}

#[async_trait]
impl UserReader for SeaOrmUserReader {
    async fn credentials(&self, email: &str) -> Result<(Uuid, String)> {
        let row = self
            .db
            .query_one_raw(raw_sql!(
                Postgres,
                "SELECT id, password_hash FROM users WHERE lower(email) = lower({email})"
            ))
            .await?
            .ok_or(Error::InvalidCredentials)?;
        Ok((row.try_get("", "id")?, row.try_get("", "password_hash")?))
    }

    async fn get(&self, id: Uuid) -> Result<User> {
        Entity::find_by_id(id)
            .one(self.db.as_ref())
            .await?
            .ok_or(Error::UserNotFound)?
            .try_into()
    }

    async fn list(&self, filters: Filters) -> Result<Page> {
        list_profiles(self.db.as_ref(), Entity::find(), filters).await
    }
}
