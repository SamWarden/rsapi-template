use crate::{
    domain::errors::{Error, Result},
    interface::password_hasher::PasswordHasher,
};
use std::sync::Arc;

pub struct PasswordService {
    pub password_hasher: Arc<dyn PasswordHasher>,
}

impl PasswordService {
    pub async fn hash_new_password(&self, password: String) -> Result<String> {
        if password.chars().count() < 10 {
            return Err(Error::WeakPassword);
        }
        self.password_hasher.hash(password).await
    }

    pub async fn verify(&self, password: String, password_hash: String) -> Result<()> {
        self.password_hasher.verify(password, password_hash).await
    }
}
