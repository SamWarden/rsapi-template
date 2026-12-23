use crate::{
    domain::{
        errors::{Error, Result},
        session::Session,
    },
    infra::db::{
        TransactionalConnection,
        schema::session::{ActiveModel, Column, Entity, unexpired},
    },
    interface::{clock::Clock, repo::session::SessionRepo},
};
use async_trait::async_trait;
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, Set, sea_query::Expr};
use std::sync::Arc;
use uuid::Uuid;

pub struct Sessions {
    pub clock: Arc<dyn Clock>,
    pub db: Arc<TransactionalConnection>,
}

#[async_trait]
impl SessionRepo for Sessions {
    async fn create(&self, session: Session) -> Result<()> {
        Entity::insert(ActiveModel {
            id: Set(session.id),
            user_id: Set(session.user_id),
            refresh_hash: Set(session.refresh_hash),
            expires_at: Set(session.expires_at),
        })
        .exec_without_returning(self.db.as_ref())
        .await?;
        Ok(())
    }

    async fn rotate(&self, session: Session, previous_hash: Vec<u8>) -> Result<()> {
        let update = Entity::update_many()
            .col_expr(Column::RefreshHash, Expr::val(session.refresh_hash))
            .col_expr(Column::ExpiresAt, Expr::val(session.expires_at))
            .filter(Column::Id.eq(session.id))
            .filter(Column::UserId.eq(session.user_id))
            .filter(Column::RefreshHash.eq(previous_hash))
            .filter(unexpired(self.clock.now()))
            .exec(self.db.as_ref())
            .await?;
        if update.rows_affected != 1 {
            return Err(Error::Unauthorized);
        }
        Ok(())
    }

    async fn revoke(&self, id: Uuid, user_id: Uuid) -> Result<()> {
        Entity::delete_by_id(id)
            .filter(Column::UserId.eq(user_id))
            .exec(self.db.as_ref())
            .await?;
        Ok(())
    }

    async fn revoke_all(&self, user_id: Uuid) -> Result<()> {
        Entity::delete_many()
            .filter(Column::UserId.eq(user_id))
            .exec(self.db.as_ref())
            .await?;
        Ok(())
    }
}
