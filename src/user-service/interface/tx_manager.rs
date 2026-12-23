use crate::domain::errors::Result;
use async_trait::async_trait;
use std::pin::{Pin, pin};

pub enum TxMode {
    ReadWrite,
    ReadOnly,
}

pub type TxOperation<'a> = Pin<&'a mut (dyn Future<Output = Result<()>> + Send + 'a)>;

#[async_trait]
pub trait TxManager: Send + Sync {
    async fn run(&self, mode: TxMode, operation: TxOperation<'_>) -> Result<()>;
}

impl dyn TxManager + '_ {
    pub async fn read_write<T: Send>(
        &self,
        operation: impl Future<Output = Result<T>> + Send,
    ) -> Result<T> {
        self.execute(TxMode::ReadWrite, operation).await
    }

    pub async fn read_only<T: Send>(
        &self,
        operation: impl Future<Output = Result<T>> + Send,
    ) -> Result<T> {
        self.execute(TxMode::ReadOnly, operation).await
    }

    async fn execute<T: Send>(
        &self,
        mode: TxMode,
        operation: impl Future<Output = Result<T>> + Send,
    ) -> Result<T> {
        // Keep the output typed here so the transaction driver stays dyn-compatible.
        let mut output = None;
        self.run(
            mode,
            pin!(async {
                output = Some(operation.await?);
                Ok(())
            }),
        )
        .await?;
        output.ok_or_else(|| {
            anyhow::anyhow!("Transaction completed without running its operation").into()
        })
    }
}
