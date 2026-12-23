use crate::{
    domain::errors::{Error, Result},
    interface::password_hasher::PasswordHasher,
};
use argon2::{
    Argon2, PasswordHash, PasswordHasher as _, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};
use async_trait::async_trait;
use std::sync::Arc;
use tokio::{sync::Semaphore, task::spawn_blocking};

pub struct ArgonPasswords {
    pub semaphore: Arc<Semaphore>,
}

#[async_trait]
impl PasswordHasher for ArgonPasswords {
    async fn hash(&self, password: String) -> Result<String> {
        self.run(move || {
            let salt = SaltString::generate(&mut OsRng);
            let hash = Argon2::default()
                .hash_password(password.as_bytes(), &salt)
                .map_err(|e| anyhow::anyhow!("Password hashing failed: {e}"))?;
            Ok(hash.to_string())
        })
        .await
    }

    async fn verify(&self, password: String, hash: String) -> Result<()> {
        self.run(move || {
            let stored = PasswordHash::new(&hash)
                .map_err(|_| anyhow::anyhow!("Invalid stored password hash"))?;
            Argon2::default()
                .verify_password(password.as_bytes(), &stored)
                .map_err(|_| Error::InvalidCredentials)
        })
        .await
    }
}

impl ArgonPasswords {
    async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let permit = self
            .semaphore
            .clone()
            .acquire_owned()
            .await
            .map_err(anyhow::Error::from)?;
        spawn_blocking(move || {
            let _permit = permit;
            work()
        })
        .await
        .map_err(anyhow::Error::from)?
    }
}
