use envconfig::Envconfig;
use sea_orm::{ConnectOptions, Database, DatabaseConnection};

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
