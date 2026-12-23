use anyhow::ensure;
use clap::{Parser, Subcommand};
use migration::{Migrator, MigratorTrait};
use std::fs;
use tokio::{net::TcpListener, signal};
use user_service::{
    config::load_config,
    di,
    infra::{db::DatabaseConfig, log::LogConfig},
    openapi_yaml,
    presentation::api,
    utils::env::Env,
};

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
            let env = Env;
            let log = LogConfig::new(
                env.parse("RUST_LOG", Some("info"))?,
                env.parse("LOG_FORMAT", Some("plain"))?,
            );
            log.init();
            let database = DatabaseConfig::new(env.url("DATABASE_URL")?)?;
            let db = database.connect().await?;
            Migrator::up(&db, None).await?;
            db.close().await?;
        }
        Command::Api => {
            let config = load_config()?;
            config.log.init();
            let addr = config.http.addr;
            let container = di::init(config)
                .await
                .map_err(|err| anyhow::anyhow!("Dependency initialization failed: {err}"))?;
            let listener = TcpListener::bind(addr).await?;
            tracing::info!(%addr, "Serving user-service");
            let result = axum::serve(listener, api::router(container.clone()))
                .with_graceful_shutdown(shutdown())
                .await;
            container.close().await;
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
