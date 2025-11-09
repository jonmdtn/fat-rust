use crate::{client::ClientError, config::ConfigError};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Client error: {0}")]
    Client(#[from] ClientError),
    #[error("Cache error: {0}")]
    Cache(String),
    #[error("Cache not ready")]
    CacheNotReady,
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),
    #[error("Server error: {0}")]
    Server(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, AppError>;
