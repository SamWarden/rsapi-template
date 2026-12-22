use crate::{domain::errors::Result, infra::db::TransactionalConnection};
use sea_orm::{ConnectionTrait, Statement};

pub(super) async fn exists(db: &TransactionalConnection, query: Statement) -> Result<bool> {
    Ok(db.query_one_raw(query).await?.is_some())
}
