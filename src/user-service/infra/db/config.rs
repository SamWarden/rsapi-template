use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use url::Url;

#[derive(Clone)]
pub struct DatabaseConfig {
    url: Url,
}

impl DatabaseConfig {
    pub fn new(url: Url) -> anyhow::Result<Self> {
        anyhow::ensure!(
            matches!(url.scheme(), "postgres" | "postgresql"),
            "DATABASE_URL must be a PostgreSQL connection URL"
        );
        Ok(Self { url })
    }

    pub async fn connect(&self) -> anyhow::Result<DatabaseConnection> {
        let mut options = ConnectOptions::new(self.url.to_string());
        options.sqlx_logging(false);
        Ok(Database::connect(options).await?)
    }
}
