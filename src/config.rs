use std::net::SocketAddr;

#[derive(Clone, Debug)]
pub struct Config {
    pub server_addr: SocketAddr,
    pub icd_api_url: String,
}

impl Config {
    pub fn from_env() -> Self {
        let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port: u16 = std::env::var("PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse()
            .expect("PORT must be a valid number");

        let server_addr = format!("{}:{}", host, port)
            .parse()
            .expect("Invalid server address");

        let icd_api_url = std::env::var("ICD_API_URL")
            .unwrap_or_else(|_| "https://fat.kote.helsedirektoratet.no/api/code-systems/ICD10".to_string());

        Self {
            server_addr,
            icd_api_url,
        }
    }
}
