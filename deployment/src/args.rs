use clap::Parser;

#[derive(Debug, Clone, clap::ValueEnum, strum_macros::IntoStaticStr)]
pub enum LogLevel {
    Debug, Info, Warn, Error
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    #[arg(long, default_value = "info")]
    pub log_level: LogLevel
}