use crate::{
    env::Env,
    infra::{db::DatabaseConfig, jwt_manager::JwtConfig},
    presentation::api::HttpConfig,
};
use anyhow::Result;
use tracing_subscriber::EnvFilter;

#[derive(Clone)]
pub struct Config {
    pub log_filter: EnvFilter,
    pub http: HttpConfig,
    pub jwt: JwtConfig,
    pub database: DatabaseConfig,
}

pub fn load_config() -> Result<Config> {
    let env = Env;
    Ok(Config {
        log_filter: load_log_filter()?,
        http: HttpConfig {
            addr: env.socket_addr("SERVER_ADDR", "0.0.0.0:8080")?,
            secure_cookies: env.bool("SECURE_COOKIES", true)?,
        },
        jwt: JwtConfig::new(
            env.secret("JWT_SECRET")?,
            env.duration("JWT_ACCESS_TTL", "30m")?,
            env.duration("JWT_REFRESH_TTL", "30d")?,
        )?,
        database: load_database_config()?,
    })
}

pub fn load_log_filter() -> Result<EnvFilter> {
    Env.parse("RUST_LOG", Some("info"))
}

pub fn load_database_config() -> Result<DatabaseConfig> {
    DatabaseConfig::new(Env.url("DATABASE_URL")?)
}
