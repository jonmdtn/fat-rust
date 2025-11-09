use async_trait::async_trait;
use serde::Deserialize;
use thiserror::Error;

const FAT_API_MAX_PAGE_SIZE: u32 = 5000;
const MAX_CONCURRENT_REQUESTS: usize = 10;

pub struct CodeSystemClient {
    client: reqwest::Client,
    base_url: String,
}

#[derive(Debug, Error)]
pub enum ClientError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Task join error: {0}")]
    TaskJoin(#[from] tokio::task::JoinError),
}

pub type Result<T> = std::result::Result<T, ClientError>;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FatApiResponse {
    pub data: Vec<serde_json::Value>,
    pub total_pages: u32,
    pub total_records: u32,
    pub page_number: u32,
    pub page_size: u32,
    pub succeeded: bool,
}

#[async_trait]
pub trait CodeFetcher: Send + Sync {
    async fn fetch_all_codes(&self) -> Result<Vec<serde_json::Value>>;
}

impl CodeSystemClient {
    pub fn new(base_url: String) -> Result<Self> {
        let client = reqwest::Client::builder()
            .pool_max_idle_per_host(MAX_CONCURRENT_REQUESTS)
            .build()?;

        Ok(Self { client, base_url })
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub async fn fetch_page(&self, page_number: u32, page_size: u32) -> Result<FatApiResponse> {
        let url = format!(
            "{}?includeInactive=true&pageSize={}&pageNumber={}",
            self.base_url, page_size, page_number
        );

        tracing::debug!("Fetching page {} with size {}", page_number, page_size);

        let response = self
            .client
            .get(&url)
            .send()
            .await?
            .error_for_status()?
            .json::<FatApiResponse>()
            .await?;

        Ok(response)
    }

    pub async fn fetch_all_codes(&self) -> Result<Vec<serde_json::Value>> {
        self.fetch_all_codes_impl().await
    }

    async fn fetch_all_codes_impl(&self) -> Result<Vec<serde_json::Value>> {
        // First fetch to get metadata
        let first_page = self.fetch_page(1, FAT_API_MAX_PAGE_SIZE).await?;
        let total_pages = first_page.total_pages.max(1);
        let total_records = first_page.total_records as usize;

        tracing::info!(
            "Fetching {} records across {} pages in parallel",
            total_records,
            total_pages
        );

        // Pre-allocate with exact capacity
        let mut all_codes = Vec::with_capacity(total_records);
        all_codes.extend(first_page.data);

        if total_pages == 1 {
            return Ok(all_codes);
        }

        // Fetch remaining pages in parallel batches
        let base_url = self.base_url.clone();

        for chunk_start in (2..=total_pages).step_by(MAX_CONCURRENT_REQUESTS) {
            let chunk_end = (chunk_start + MAX_CONCURRENT_REQUESTS as u32 - 1).min(total_pages);

            let mut tasks = Vec::new();

            for page in chunk_start..=chunk_end {
                let client = self.client.clone();
                let base_url = base_url.clone();
                let task = tokio::spawn(async move {
                    let url = format!(
                        "{}?includeInactive=true&pageSize={}&pageNumber={}",
                        base_url, FAT_API_MAX_PAGE_SIZE, page
                    );
                    client
                        .get(&url)
                        .send()
                        .await?
                        .error_for_status()?
                        .json::<FatApiResponse>()
                        .await
                });
                tasks.push((page, task));
            }

            // Collect results maintaining order
            for (page, task) in tasks {
                let response = task.await??;
                tracing::debug!("Fetched page {} ({} items)", page, response.data.len());
                all_codes.extend(response.data);
            }

            tracing::info!(
                "Progress: {}/{} pages fetched",
                chunk_end.min(total_pages),
                total_pages
            );
        }

        tracing::info!(
            "Successfully fetched {} codes from {}",
            all_codes.len(),
            self.base_url
        );
        Ok(all_codes)
    }
}

#[async_trait]
impl CodeFetcher for CodeSystemClient {
    async fn fetch_all_codes(&self) -> Result<Vec<serde_json::Value>> {
        self.fetch_all_codes_impl().await
    }
}
