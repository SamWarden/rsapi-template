use super::schema::outbox::{Column, Entity};
use crate::interface::event_publisher::PendingEvent;
use sea_orm::{
    ColumnTrait, DatabaseConnection, DatabaseTransaction, DbErr, EntityTrait, QueryFilter,
    QueryOrder, QuerySelect, QueryTrait,
    sea_query::{Expr, ExprTrait, LockBehavior, LockType},
};
use time::OffsetDateTime;
use uuid::Uuid;

const BATCH_SIZE: u64 = 100;

pub async fn pending(tx: &DatabaseTransaction) -> Result<Vec<PendingEvent>, DbErr> {
    let rows = Entity::find()
        .filter(Column::PublishedAt.is_null())
        // A batch of persistent failures must not block new events.
        .order_by_asc(Column::Attempts)
        .order_by_asc(Column::OccurredAt)
        .order_by_asc(Column::Id)
        .limit(BATCH_SIZE)
        .lock_with_behavior(LockType::Update, LockBehavior::SkipLocked)
        .all(tx)
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| PendingEvent {
            id: row.id,
            event_type: row.event_type,
            occurred_at: row.occurred_at,
            data: row.data,
        })
        .collect())
}

pub async fn mark_published(
    tx: &DatabaseTransaction,
    ids: Vec<Uuid>,
    now: OffsetDateTime,
) -> Result<(), DbErr> {
    if !ids.is_empty() {
        Entity::update_many()
            .col_expr(Column::PublishedAt, Expr::val(now))
            .filter(Column::Id.is_in(ids))
            .exec(tx)
            .await?;
    }
    Ok(())
}

pub async fn mark_failed(tx: &DatabaseTransaction, ids: Vec<Uuid>) -> Result<(), DbErr> {
    if !ids.is_empty() {
        Entity::update_many()
            .col_expr(Column::Attempts, Expr::col(Column::Attempts).add(1))
            .filter(Column::Id.is_in(ids))
            .exec(tx)
            .await?;
    }
    Ok(())
}

pub async fn delete_expired(db: &DatabaseConnection, cutoff: OffsetDateTime) -> Result<(), DbErr> {
    let expired = Entity::find()
        .select_only()
        .column(Column::Id)
        .filter(Column::PublishedAt.lte(cutoff))
        .order_by_asc(Column::PublishedAt)
        .limit(BATCH_SIZE)
        .lock_with_behavior(LockType::Update, LockBehavior::SkipLocked)
        .into_query();
    Entity::delete_many()
        .filter(Column::Id.in_subquery(expired))
        .exec(db)
        .await?;
    Ok(())
}
