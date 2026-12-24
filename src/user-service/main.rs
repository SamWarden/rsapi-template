use anyhow::ensure;
use clap::{Parser, Subcommand};
use migration::{Migrator, MigratorTrait};
use std::fs;
use tokio::{net::TcpListener, signal};
use user_service::{
    config::load_config,
    di,
    infra::{clock::UtcClock, db::DatabaseConfig, log::LogConfig, nats::JetStreamPublisher},
    openapi_yaml,
    presentation::{
        api,
        outbox::{OutboxConfig, OutboxWorker},
    },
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
    /// Publish pending domain events to NATS JetStream.
    Outbox,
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
            let db = init_database(&Env)?.connect().await?;
            Migrator::up(&db, None).await?;
            db.close().await?;
        }
        Command::Outbox => {
            let env = Env;
            let config = OutboxConfig::load(&env)?;
            let db = init_database(&env)?.connect().await?;
            let publisher = JetStreamPublisher::connect(&config.nats_url).await?;
            let worker = OutboxWorker {
                db: &db,
                clock: &UtcClock::default(),
                publisher: &publisher,
                retention: config.retention,
            };
            tracing::info!("Starting outbox worker");
            worker.run(config.interval, shutdown()).await;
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

fn init_database(env: &Env) -> anyhow::Result<DatabaseConfig> {
    LogConfig::new(
        env.parse("RUST_LOG", Some("info"))?,
        env.parse("LOG_FORMAT", Some("plain"))?,
    )
    .init();
    DatabaseConfig::new(env.url("DATABASE_URL")?)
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
