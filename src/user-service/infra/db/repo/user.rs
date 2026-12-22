use super::common::exists;
use crate::{
    domain::{
        errors::{Error, Result},
        user::User,
    },
    infra::db::{TransactionalConnection, converters::user::status, schema::user::Entity},
    interface::repo::user::UserRepo,
};
use async_trait::async_trait;
use sea_orm::{ConnectionTrait, EntityTrait, QuerySelect, raw_sql};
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
            .one(self.db.as_ref())
            .await?
            .ok_or(Error::UserNotFound)?
            .try_into()
    }

    async fn username_exists(&self, username: &str) -> Result<bool> {
        exists(
            self.db.as_ref(),
            raw_sql!(Postgres, "SELECT 1 FROM users WHERE username = {username}"),
        )
        .await
    }

    async fn add(&self, user: &User, password_hash: &str) -> Result<()> {
        let state = status(user.status);
        self.db
            .execute_raw(raw_sql!(
                Postgres,
                "INSERT INTO users (
                    id, email, password_hash, username, first_name, last_name,
                    status, created_at, updated_at
                ) VALUES (
                    {user.id}, {user.email}, {password_hash}, {user.username},
                    {user.first_name}, {user.last_name}, {state}, {user.created_at}, {user.updated_at}
                )"
            ))
            .await?;
        Ok(())
    }

    async fn save(&self, user: &User) -> Result<()> {
        let state = status(user.status);
        self.db
            .execute_raw(raw_sql!(
                Postgres,
                "UPDATE users
                 SET username = {user.username}, first_name = {user.first_name},
                     last_name = {user.last_name}, status = {state}, updated_at = {user.updated_at}
                 WHERE id = {user.id}"
            ))
            .await?;
        Ok(())
    }
}
