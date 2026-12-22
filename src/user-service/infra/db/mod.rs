mod reader;
mod repos;
pub mod tx_manager;
mod users;

use crate::domain::errors::Error;
use envconfig::Envconfig;
use sea_orm::{ConnectOptions, Database, DatabaseConnection, DbErr, RuntimeErr};

#[derive(Envconfig)]
pub struct DatabaseConfig {
    #[envconfig(from = "DATABASE_URL")]
    url: url::Url,
}

impl DatabaseConfig {
    pub async fn connect(self) -> anyhow::Result<DatabaseConnection> {
        anyhow::ensure!(
            matches!(self.url.scheme(), "postgres" | "postgresql"),
            "DATABASE_URL must be a PostgreSQL connection URL"
        );
        let mut options = ConnectOptions::new(self.url.to_string());
        options.sqlx_logging(false);
        Ok(Database::connect(options).await?)
    }
}

impl From<DbErr> for Error {
    fn from(err: DbErr) -> Self {
        if let DbErr::Exec(RuntimeErr::SqlxError(e)) | DbErr::Query(RuntimeErr::SqlxError(e)) = &err
            && let Some(db) = e.as_database_error()
        {
            match db.constraint() {
                Some("users_username_key") => return Error::UsernameTaken,
                Some("users_email_key") => return Error::EmailTaken,
                _ => {}
            }
        }
        Self::Unexpected(err.into())
    }
}
