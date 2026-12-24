use crate::{
    infra::db::outbox,
    interface::{clock::Clock, event_publisher::EventPublisher},
    utils::env::Env,
};
use futures_util::future::join_all;
use sea_orm::{DatabaseConnection, TransactionTrait};
use std::time::Duration;
use tokio::time::{MissedTickBehavior, interval};

pub struct OutboxConfig {
    pub nats_url: String,
    pub interval: Duration,
    pub retention: Option<time::Duration>,
}

impl OutboxConfig {
    pub fn load(env: &Env) -> anyhow::Result<Self> {
        let interval = env.duration("OUTBOX_INTERVAL", "1s")?;
        anyhow::ensure!(!interval.is_zero(), "OUTBOX_INTERVAL must be positive");
        let retention = env.duration("OUTBOX_RETENTION", "0s")?;
        let retention = time::Duration::try_from(retention)
            .map_err(|_| anyhow::anyhow!("OUTBOX_RETENTION is too large"))?;
        let url: url::Url = env.parse("NATS_URL", Some("nats://127.0.0.1:4222"))?;
        anyhow::ensure!(
            matches!(url.scheme(), "nats" | "tls") && url.has_host(),
            "Invalid NATS_URL"
        );
        Ok(Self {
            nats_url: url.into(),
            interval,
            retention: (!retention.is_zero()).then_some(retention),
        })
    }
}

pub struct OutboxWorker<'a> {
    pub db: &'a DatabaseConnection,
    pub clock: &'a dyn Clock,
    pub publisher: &'a dyn EventPublisher,
    pub retention: Option<time::Duration>,
}

impl OutboxWorker<'_> {
    pub async fn run(&self, period: Duration, shutdown: impl Future<Output = ()>) {
        let mut ticks = interval(period);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
        tokio::pin!(shutdown);
        loop {
            tokio::select! {
                biased;
                () = &mut shutdown => break,
                _ = ticks.tick() => {
                    if let Err(error) = self.run_once().await {
                        tracing::error!(%error, "Outbox iteration failed");
                    }
                }
            }
        }
    }

    pub async fn run_once(&self) -> anyhow::Result<()> {
        let tx = self.db.begin().await?;
        let events = outbox::pending(&tx).await?;
        let results = join_all(events.iter().map(|event| self.publisher.publish(event))).await;
        let mut published = Vec::new();
        let mut failed = Vec::new();
        for (event, result) in events.into_iter().zip(results) {
            match result {
                Ok(()) => published.push(event.id),
                Err(error) => {
                    tracing::warn!(%error, event_id = %event.id, event_type = %event.event_type, "Event publication failed");
                    failed.push(event.id);
                }
            }
        }
        outbox::mark_published(&tx, published, self.clock.now()).await?;
        outbox::mark_failed(&tx, failed).await?;
        tx.commit().await?;

        if let Some(retention) = self.retention {
            outbox::delete_expired(self.db, self.clock.now().saturating_sub(retention)).await?;
        }
        Ok(())
    }
}
