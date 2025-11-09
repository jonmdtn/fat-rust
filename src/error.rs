use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("HTTP client error: {0}")]
    HttpClient(#[from] reqwest::Error),

    #[error("Cache error: {0}")]
    Cache(String),

    #[error("Cache not ready")]
    CacheNotReady,
}

pub type Result<T> = std::result::Result<T, AppError>;
