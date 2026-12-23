use crate::{
    infra::{db::DatabaseConfig, jwt_manager::JwtConfig, log::LogConfig},
    presentation::api::HttpConfig,
    utils::env::Env,
};
use anyhow::Result;

#[derive(Clone)]
pub struct Config {
    pub log: LogConfig,
    pub http: HttpConfig,
    pub jwt: JwtConfig,
    pub database: DatabaseConfig,
}

pub fn load_config() -> Result<Config> {
    let env = Env;
    Ok(Config {
        log: LogConfig::new(
            env.parse("RUST_LOG", Some("info"))?,
            env.parse("LOG_FORMAT", Some("plain"))?,
        ),
        http: HttpConfig {
            addr: env.socket_addr("SERVER_ADDR", "0.0.0.0:8080")?,
            secure_cookies: env.bool("SECURE_COOKIES", true)?,
        },
        jwt: JwtConfig::new(
            env.secret("JWT_SECRET")?,
            env.duration("JWT_ACCESS_TTL", "30m")?,
            env.duration("JWT_REFRESH_TTL", "30d")?,
        )?,
        database: DatabaseConfig::new(env.url("DATABASE_URL")?)?,
    })
}
