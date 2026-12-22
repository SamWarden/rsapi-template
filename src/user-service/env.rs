use anyhow::{Result, anyhow, bail};
use secrecy::SecretString;
use std::{
    env::{self, VarError},
    net::SocketAddr,
    str::FromStr,
    time::Duration,
};
use url::Url;

pub(crate) struct Env;

impl Env {
    pub fn secret(&self, key: &str) -> Result<SecretString> {
        self.read(key, None).map(SecretString::from)
    }

    pub fn url(&self, key: &str) -> Result<Url> {
        self.parse(key, None)
    }

    pub fn socket_addr(&self, key: &str, default: &str) -> Result<SocketAddr> {
        self.parse(key, Some(default))
    }

    pub fn bool(&self, key: &str, default: bool) -> Result<bool> {
        self.parse(key, Some(if default { "true" } else { "false" }))
    }

    pub fn duration(&self, key: &str, default: &str) -> Result<Duration> {
        self.parse::<humantime::Duration>(key, Some(default))
            .map(Into::into)
    }

    pub fn parse<T: FromStr>(&self, key: &str, default: Option<&str>) -> Result<T> {
        self.read(key, default)?
            .parse()
            .map_err(|_| anyhow!("Invalid value for {key}"))
    }

    fn read(&self, key: &str, default: Option<&str>) -> Result<String> {
        match env::var(key) {
            Ok(value) => Ok(value),
            Err(VarError::NotPresent) => default
                .map(str::to_owned)
                .ok_or_else(|| anyhow!("Required environment variable {key} is missing")),
            Err(VarError::NotUnicode(_)) => bail!("{key} must be valid UTF-8"),
        }
    }
}
