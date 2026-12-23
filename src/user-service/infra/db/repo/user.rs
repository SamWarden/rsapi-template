use crate::{
    domain::{
        errors::{Error, Result},
        user::User,
    },
    infra::db::{
        TransactionalConnection,
        converters::user::profile_changes,
        errors::user_write_error,
        schema::user::{ActiveModel, Column, Entity, Profile},
    },
    interface::repo::user::UserRepo,
};
use async_trait::async_trait;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, QuerySelect, SelectExt, Set};
use std::sync::Arc;
use uuid::Uuid;

pub struct Users {
    pub db: Arc<TransactionalConnection>,
}

#[async_trait]
impl UserRepo for Users {
    async fn acquire(&self, id: Uuid) -> Result<User> {
        Entity::find_by_id(id)
            .lock_exclusive()
            .into_partial_model::<Profile>()
            .one(self.db.as_ref())
            .await?
            .ok_or(Error::UserNotFound)?
            .try_into()
    }

    async fn username_exists(&self, username: &str) -> Result<bool> {
        Ok(Entity::find()
            .filter(Column::Username.eq(username))
            .exists(self.db.as_ref())
            .await?)
    }

    async fn add(&self, user: &User, password_hash: &str) -> Result<()> {
        Entity::insert(ActiveModel {
            email: Set(user.email.clone()),
            password_hash: Set(password_hash.to_owned()),
            created_at: Set(user.created_at),
            ..profile_changes(user)
        })
        .exec_without_returning(self.db.as_ref())
        .await
        .map_err(|err| user_write_error(err, user))?;
        Ok(())
    }

    async fn update(&self, user: &User) -> Result<()> {
        Entity::update(profile_changes(user))
            .exec_without_returning(self.db.as_ref())
            .await
            .map_err(|err| user_write_error(err, user))?;
        Ok(())
    }
}
