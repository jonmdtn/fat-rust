use crate::models::ApiResponse;
use std::sync::Arc;

const FAT_API_MAX_PAGE_SIZE: u32 = 5000;
const MAX_CONCURRENT_REQUESTS: usize = 10;

pub struct CodeSystemClient {
    client: reqwest::Client,
    base_url: String,
}

impl CodeSystemClient {
    pub fn new(base_url: String) -> Self {
        Self {
            client: reqwest::Client::builder()
                .pool_max_idle_per_host(MAX_CONCURRENT_REQUESTS)
                .build()
                .expect("Failed to build HTTP client"),
            base_url,
        }
    }

    pub async fn fetch_page(&self, page_number: u32, page_size: u32) -> Result<ApiResponse, reqwest::Error> {
        let url = format!(
            "{}?includeInactive=true&pageSize={}&pageNumber={}",
            self.base_url, page_size, page_number
        );

        tracing::debug!("Fetching page {} with size {}", page_number, page_size);

        let response = self.client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse>()
            .await?;

        Ok(response)
    }

    pub async fn fetch_all_codes(&self) -> Result<Vec<serde_json::Value>, reqwest::Error> {
        // First fetch to get metadata
        let first_page = self.fetch_page(1, FAT_API_MAX_PAGE_SIZE).await?;
        let total_pages = first_page.total_pages;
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
        let client = Arc::new(self.client.clone());
        let base_url = self.base_url.clone();

        for chunk_start in (2..=total_pages).step_by(MAX_CONCURRENT_REQUESTS) {
            let chunk_end = (chunk_start + MAX_CONCURRENT_REQUESTS as u32 - 1).min(total_pages);

            let mut tasks = Vec::new();

            for page in chunk_start..=chunk_end {
                let client = Arc::clone(&client);
                let base_url = base_url.clone();
                let task = tokio::spawn(async move {
                    let url = format!(
                        "{}?includeInactive=true&pageSize={}&pageNumber={}",
                        base_url, FAT_API_MAX_PAGE_SIZE, page
                    );
                    client.get(&url).send().await?.json::<ApiResponse>().await
                });
                tasks.push((page, task));
            }

            // Collect results maintaining order
            for (page, task) in tasks {
                match task.await {
                    Ok(Ok(response)) => {
                        all_codes.extend(response.data);
                    }
                    Ok(Err(e)) => {
                        tracing::error!("Failed to fetch page {}: {}", page, e);
                        return Err(e);
                    }
                    Err(e) => {
                        // Task panicked or was cancelled - this should not happen in normal operation
                        panic!("Task failed for page {}: {}", page, e);
                    }
                }
            }

            tracing::info!("Progress: {}/{} pages fetched", chunk_end.min(total_pages), total_pages);
        }

        tracing::info!("Successfully fetched {} codes from {}", all_codes.len(), self.base_url);
        Ok(all_codes)
    }
}
