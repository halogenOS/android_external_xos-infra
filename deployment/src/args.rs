use clap::Parser;
use tracing::{level_filters::LevelFilter, Level};

#[derive(Debug, Clone, clap::ValueEnum, strum_macros::IntoStaticStr)]
pub enum LogLevel {
    Debug, Info, Warn, Error
}

impl From<LogLevel> for LevelFilter {
    fn from(value: LogLevel) -> Self {
        match value {
            LogLevel::Debug => Level::DEBUG.into(),
            LogLevel::Info => Level::INFO.into(),
            LogLevel::Warn => Level::WARN.into(),
            LogLevel::Error => Level::ERROR.into(),
        }
    }
}

#[derive(Debug, Clone, clap::ValueEnum, strum_macros::IntoStaticStr)]
pub enum LogFormat {
    JSON, Console
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    #[arg(long, default_value = "info", env = "LOG_LEVEL")]
    pub log_level: LogLevel,
    #[arg(long, default_value = "console", env = "LOG_FORMAT")]
    pub log_format: LogFormat,
}