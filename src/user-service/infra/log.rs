use std::str::FromStr;
use tracing_subscriber::EnvFilter;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogFormat {
    Json,
    Plain,
}

impl FromStr for LogFormat {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "json" => Ok(Self::Json),
            "plain" => Ok(Self::Plain),
            _ => Err("expected json or plain"),
        }
    }
}

#[derive(Clone)]
pub struct LogConfig {
    pub level: EnvFilter,
    pub format: LogFormat,
}

impl LogConfig {
    pub fn new(level: EnvFilter, format: LogFormat) -> Self {
        Self { level, format }
    }

    pub fn init(&self) {
        let subscriber = tracing_subscriber::fmt().with_env_filter(self.level.clone());
        match self.format {
            LogFormat::Json => subscriber.json().init(),
            LogFormat::Plain => subscriber.with_ansi(false).init(),
        }
    }
}
