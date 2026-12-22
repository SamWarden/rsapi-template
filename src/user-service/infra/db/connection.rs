use super::session::DbSession;
use async_trait::async_trait;
use sea_orm::{
    ConnectionTrait, DatabaseExecutor, DbBackend, DbErr, ExecResult, QueryResult, Statement,
};
use std::sync::Arc;

pub type TransactionalConnection = SessionConnection<true>;
pub type ReadConnection = SessionConnection<false>;

pub struct SessionConnection<const REQUIRE_TX: bool> {
    session: Arc<DbSession>,
}

impl<const REQUIRE_TX: bool> SessionConnection<REQUIRE_TX> {
    pub fn new(session: Arc<DbSession>) -> Self {
        Self { session }
    }
}

#[async_trait]
impl<const REQUIRE_TX: bool> ConnectionTrait for SessionConnection<REQUIRE_TX> {
    fn get_database_backend(&self) -> DbBackend {
        self.session.pool.get_database_backend()
    }

    async fn execute_raw(&self, stmt: Statement) -> Result<ExecResult, DbErr> {
        self.with_executor(async move |db| db.execute_raw(stmt).await)
            .await
    }

    async fn execute_unprepared(&self, sql: &str) -> Result<ExecResult, DbErr> {
        self.with_executor(async move |db| db.execute_unprepared(sql).await)
            .await
    }

    async fn query_one_raw(&self, stmt: Statement) -> Result<Option<QueryResult>, DbErr> {
        self.with_executor(async move |db| db.query_one_raw(stmt).await)
            .await
    }

    async fn query_all_raw(&self, stmt: Statement) -> Result<Vec<QueryResult>, DbErr> {
        self.with_executor(async move |db| db.query_all_raw(stmt).await)
            .await
    }
}

impl<const REQUIRE_TX: bool> SessionConnection<REQUIRE_TX> {
    async fn with_executor<T>(
        &self,
        operation: impl AsyncFnOnce(DatabaseExecutor<'_>) -> Result<T, DbErr>,
    ) -> Result<T, DbErr> {
        // Keep the transaction borrowed until the statement finishes.
        let transaction = self.session.transaction.lock().await;
        match transaction.as_ref() {
            Some(tx) => operation(tx.into()).await,
            None if REQUIRE_TX => Err(DbErr::Custom(
                "Repository operation requires an active transaction".into(),
            )),
            None => operation(self.session.pool.as_ref().into()).await,
        }
    }
}
