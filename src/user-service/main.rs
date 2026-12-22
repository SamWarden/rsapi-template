use anyhow::{Context, ensure};
use clap::{Parser, Subcommand};
use migration::{Migrator, MigratorTrait};
use sea_orm::{ConnectOptions, Database};
use std::{env, fs};
use tokio::{net::TcpListener, signal};
use tracing_subscriber::EnvFilter;
use user_service::{config, di, openapi_yaml, presentation::api};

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
        command => {
            let cfg = config::Config::load()?;
            tracing_subscriber::fmt()
                .with_env_filter(EnvFilter::try_new(cfg.log_filter)?)
                .init();
            let mut options =
                ConnectOptions::new(env::var("DATABASE_URL").context("DATABASE_URL is required")?);
            options.sqlx_logging(false);
            let db = Database::connect(options).await?;
            if matches!(command, Command::Migrate) {
                Migrator::up(&db, None).await?;
            } else {
                let container = di::init(db.clone(), cfg.auth, config::jwt_secret()?)
                    .await
                    .map_err(|err| anyhow::anyhow!("Dependency initialization failed: {err}"))?;
                let listener = TcpListener::bind(cfg.addr).await?;
                tracing::info!(addr=%cfg.addr,"Serving user-service");
                let result = axum::serve(listener, api::router(container.clone()))
                    .with_graceful_shutdown(shutdown())
                    .await;
                container.close().await;
                result?;
            }
            db.close().await?;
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
