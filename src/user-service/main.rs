use anyhow::ensure;
use clap::{Parser, Subcommand};
use envconfig::Envconfig;
use migration::{Migrator, MigratorTrait};
use std::fs;
use tokio::{net::TcpListener, signal};
use tracing_subscriber::EnvFilter;
use user_service::{
    di,
    infra::{
        db::DatabaseConfig,
        jwt_manager::{HmacJwtManager, JwtConfig},
    },
    openapi_yaml,
    presentation::api,
};

#[derive(Envconfig)]
struct LoggingConfig {
    #[envconfig(from = "RUST_LOG", default = "info")]
    filter: EnvFilter,
}

fn init_logging() -> anyhow::Result<()> {
    let config = LoggingConfig::init_from_env()?;
    tracing_subscriber::fmt()
        .with_env_filter(config.filter)
        .init();
    Ok(())
}

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Serve the HTTP API.
    Api,
    /// Apply pending PostgreSQL migrations.
    Migrate,
    /// Write openapi.yaml.
    OpenapiDump,
    /// Fail if openapi.yaml differs from the served contract.
    OpenapiCheck,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    match Cli::parse().command {
        Command::OpenapiDump => fs::write("openapi.yaml", openapi_yaml())?,
        Command::OpenapiCheck => ensure!(
            fs::read_to_string("openapi.yaml")? == openapi_yaml(),
            "OpenAPI is stale. Run just openapi"
        ),
        Command::Migrate => {
            init_logging()?;
            let db = DatabaseConfig::init_from_env()?.connect().await?;
            Migrator::up(&db, None).await?;
            db.close().await?;
        }
        Command::Api => {
            init_logging()?;
            let http = api::HttpConfig::init_from_env()?;
            let addr = http.addr;
            let jwt = HmacJwtManager::new(JwtConfig::init_from_env()?)?;
            let db = DatabaseConfig::init_from_env()?.connect().await?;
            let container = di::init(db.clone(), http, jwt)
                .await
                .map_err(|err| anyhow::anyhow!("Dependency initialization failed: {err}"))?;
            let listener = TcpListener::bind(addr).await?;
            tracing::info!(%addr, "Serving user-service");
            let result = axum::serve(listener, api::router(container.clone()))
                .with_graceful_shutdown(shutdown())
                .await;
            container.close().await;
            db.close().await?;
            result?;
        }
    }
    Ok(())
}

async fn shutdown() {
    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("install SIGTERM handler")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = signal::ctrl_c() => {},
        () = terminate => {},
    }
    tracing::info!("Shutting down");
}
