use std::net::SocketAddr;
use thiserror::Error;

#[derive(Clone, Debug)]
pub struct Config {
    pub server_addr: SocketAddr,
    pub fat_api_base_url: String,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("invalid port value: {0}")]
    InvalidPort(#[from] std::num::ParseIntError),
    #[error("invalid server address: {0}")]
    InvalidAddr(#[from] std::net::AddrParseError),
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port: u16 = std::env::var("PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse()
            .map_err(ConfigError::InvalidPort)?;

        let server_addr = format!("{}:{}", host, port)
            .parse()
            .map_err(ConfigError::InvalidAddr)?;

        let fat_api_base_url = std::env::var("FAT_API_BASE_URL").unwrap_or_else(|_| {
            "https://fat.kote.helsedirektoratet.no/api/code-systems".to_string()
        });

        Ok(Self {
            server_addr,
            fat_api_base_url,
        })
    }
}
