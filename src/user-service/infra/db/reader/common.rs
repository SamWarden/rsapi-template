use crate::{
    application::user::dto::{Filters, Order, Page, Pagination},
    domain::{errors::Result, user::User},
    infra::db::{
        ReadConnection,
        converters::user::status,
        schema::user::{Column, Entity, Profile},
    },
};
use sea_orm::{ColumnTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Select};

pub(super) async fn list_profiles(
    db: &ReadConnection,
    mut query: Select<Entity>,
    filters: Filters,
) -> Result<Page> {
    if !filters.user_id.is_empty() {
        query = query.filter(Column::Id.is_in(filters.user_id));
    }
    if !filters.status.is_empty() {
        query = query.filter(Column::Status.is_in(filters.status.into_iter().map(status)));
    }
    let total = query.clone().count(db).await?;
    let column = Column::from(filters.sort_by);
    query = match filters.order_by {
        Order::Asc => query.order_by_asc(column),
        Order::Desc => query.order_by_desc(column),
    };
    if !matches!(column, Column::Id) {
        query = query.order_by_asc(Column::Id);
    }
    let data = query
        .limit(filters.limit)
        .offset(filters.offset)
        .into_partial_model::<Profile>()
        .all(db)
        .await?
        .into_iter()
        .map(User::try_from)
        .collect::<Result<_>>()?;
    Ok(Page {
        data,
        pagination: Pagination {
            total,
            limit: filters.limit,
            offset: filters.offset,
        },
    })
}
