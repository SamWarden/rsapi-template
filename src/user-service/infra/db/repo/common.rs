use crate::{domain::errors::Result, infra::db::TransactionalConnection};
use sea_orm::{
    ConnectionTrait,
    sea_query::{Query, extension::postgres::PgFunc},
};

pub(super) async fn lock_transaction(db: &TransactionalConnection, key: i64) -> Result<()> {
    let lock = Query::select()
        .expr(PgFunc::advisory_xact_lock(key))
        .to_owned();
    db.query_one(&lock).await?;
    Ok(())
}
