use super::session::DbSession;
use super::users::{self, Column, Entity};
use crate::{
    application::{
        auth::Identity,
        user::{
            dto::{Order, Page, Pagination, SortBy},
            query::get_users::ListUsers,
        },
    },
    domain::{
        errors::{Error, Result},
        user::User,
    },
    interface::reader::user::UserReader,
};
use async_trait::async_trait;
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, raw_sql, sea_query::Expr,
};
use std::sync::Arc;
use uuid::Uuid;

pub struct SeaOrmUserReader {
    pub session: Arc<DbSession>,
}

#[async_trait]
impl UserReader for SeaOrmUserReader {
    async fn credentials(&self, email: &str) -> Result<(Uuid, String)> {
        let read = self.session.read().await;
        let connection = read.executor();
        let row = connection
            .query_one_raw(raw_sql!(
                Postgres,
                "SELECT id, password_hash FROM users WHERE lower(email) = lower({email})"
            ))
            .await?
            .ok_or(Error::InvalidCredentials)?;
        Ok((row.try_get("", "id")?, row.try_get("", "password_hash")?))
    }

    async fn initialized(&self) -> Result<bool> {
        let read = self.session.read().await;
        let connection = read.executor();
        Ok(connection
            .query_one_raw(raw_sql!(Postgres, "SELECT 1 FROM admins LIMIT 1"))
            .await?
            .is_some())
    }

    async fn authenticate(&self, identity: Identity) -> Result<bool> {
        let read = self.session.read().await;
        let connection = read.executor();
        let row = connection
            .query_one_raw(raw_sql!(
                Postgres,
                "SELECT EXISTS(SELECT 1 FROM admins a WHERE a.user_id = u.id) AS is_admin
             FROM sessions s JOIN users u ON u.id = s.user_id
             WHERE s.id = {identity.session_id} AND u.id = {identity.user_id}
             AND u.status = 'active' AND s.expires_at > now()"
            ))
            .await?
            .ok_or(Error::Unauthorized)?;
        Ok(row.try_get("", "is_admin")?)
    }

    async fn get(&self, id: Uuid) -> Result<User> {
        let read = self.session.read().await;
        let connection = read.executor();
        Entity::find_by_id(id)
            .one(&connection)
            .await?
            .map(Into::into)
            .ok_or(Error::UserNotFound)
    }

    async fn list(
        &self,
        ListUsers {
            admins_only,
            filters: f,
        }: ListUsers,
    ) -> Result<Page> {
        let read = self.session.read().await;
        let connection = read.executor();
        let mut query = Entity::find();
        if admins_only {
            query = query.filter(Expr::cust("users.id IN (SELECT user_id FROM admins)"));
        }
        if !f.user_id.is_empty() {
            query = query.filter(Column::Id.is_in(f.user_id));
        }
        if !f.status.is_empty() {
            query = query.filter(Column::Status.is_in(f.status.into_iter().map(users::status)));
        }
        let total = query.clone().count(&connection).await?;
        let column = match f.sort_by {
            SortBy::Id => Column::Id,
            SortBy::Email => Column::Email,
            SortBy::Username => Column::Username,
            SortBy::FirstName => Column::FirstName,
            SortBy::LastName => Column::LastName,
            SortBy::Status => Column::Status,
            SortBy::CreatedAt => Column::CreatedAt,
            SortBy::UpdatedAt => Column::UpdatedAt,
        };
        query = match f.order_by {
            Order::Asc => query.order_by_asc(column),
            Order::Desc => query.order_by_desc(column),
        };
        if !matches!(column, Column::Id) {
            query = query.order_by_asc(Column::Id);
        }
        let data = query
            .limit(f.limit)
            .offset(f.offset)
            .all(&connection)
            .await?
            .into_iter()
            .map(User::from)
            .collect();
        Ok(Page {
            data,
            pagination: Pagination {
                total,
                limit: f.limit,
                offset: f.offset,
            },
        })
    }
}
