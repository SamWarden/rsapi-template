use anyhow::{Context, ensure};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use std::{env, fs};

#[derive(Deserialize)]
pub struct Config {
    pub addr: std::net::SocketAddr,
    pub log_filter: String,
    pub auth: AuthConfig,
}

#[derive(Deserialize, Clone)]
pub struct AuthConfig {
    pub secure_cookies: bool,
    pub access_seconds: i64,
    pub refresh_seconds: i64,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let path = env::var("CONFIG_PATH").unwrap_or_else(|_| "configs/dev.toml".into());
        let cfg: Self = toml::from_str(&fs::read_to_string(path)?)?;
        ensure!(
            cfg.auth.access_seconds > 0
                && cfg.auth.refresh_seconds > cfg.auth.access_seconds
                && cfg.auth.refresh_seconds <= 31_536_000,
            "Invalid token lifetimes"
        );
        Ok(cfg)
    }
}

pub fn jwt_secret() -> anyhow::Result<SecretString> {
    let secret: SecretString = env::var("JWT_SECRET")
        .context("JWT_SECRET is required")?
        .into();
    ensure!(
        secret.expose_secret().len() >= 32,
        "JWT_SECRET must be at least 32 bytes"
    );
    Ok(secret)
}
