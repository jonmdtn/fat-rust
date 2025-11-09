use crate::models::{ApiResponse, IcdCode};
use reqwest;
use std::sync::Arc;

const BASE_URL: &str = "https://fat.kote.helsedirektoratet.no/api/code-systems/ICD10";
const MAX_PAGE_SIZE: u32 = 5000;
const MAX_CONCURRENT_REQUESTS: usize = 10;

pub struct IcdClient {
    client: reqwest::Client,
}

impl IcdClient {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::builder()
                .pool_max_idle_per_host(MAX_CONCURRENT_REQUESTS)
                .build()
                .expect("Failed to build HTTP client"),
        }
    }

    pub async fn fetch_page(&self, page_number: u32, page_size: u32) -> Result<ApiResponse, reqwest::Error> {
        let url = format!(
            "{}?includeInactive=true&pageSize={}&pageNumber={}",
            BASE_URL, page_size, page_number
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

    pub async fn fetch_all_codes(&self) -> Result<Vec<IcdCode>, reqwest::Error> {
        // First fetch to get metadata
        let first_page = self.fetch_page(1, MAX_PAGE_SIZE).await?;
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

        for chunk_start in (2..=total_pages).step_by(MAX_CONCURRENT_REQUESTS) {
            let chunk_end = (chunk_start + MAX_CONCURRENT_REQUESTS as u32 - 1).min(total_pages);

            let mut tasks = Vec::new();

            for page in chunk_start..=chunk_end {
                let client = Arc::clone(&client);
                let task = tokio::spawn(async move {
                    let url = format!(
                        "{}?includeInactive=true&pageSize={}&pageNumber={}",
                        BASE_URL, MAX_PAGE_SIZE, page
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

        tracing::info!("Successfully fetched {} ICD codes", all_codes.len());
        Ok(all_codes)
    }
}

impl Default for IcdClient {
    fn default() -> Self {
        Self::new()
    }
}
