use crate::models::ApiResponse;
use reqwest;

const BASE_URL: &str = "https://fat.kote.helsedirektoratet.no/api/code-systems/ICD10";
const MAX_PAGE_SIZE: u32 = 5000;

pub struct IcdClient {
    client: reqwest::Client,
}

impl IcdClient {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }

    pub async fn fetch_page(&self, page_number: u32, page_size: u32) -> Result<ApiResponse, reqwest::Error> {
        let url = format!(
            "{}?includeInactive=true&pageSize={}&pageNumber={}",
            BASE_URL, page_size, page_number
        );

        tracing::info!("Fetching page {} with size {}", page_number, page_size);

        let response = self.client
            .get(&url)
            .send()
            .await?
            .json::<ApiResponse>()
            .await?;

        Ok(response)
    }

    pub async fn fetch_all_pages(&self) -> Result<Vec<ApiResponse>, reqwest::Error> {
        let mut all_responses = Vec::new();

        // First fetch to get total pages
        let first_page = self.fetch_page(1, MAX_PAGE_SIZE).await?;
        let total_pages = first_page.total_pages;

        tracing::info!(
            "Total pages: {}, Total records: {}",
            total_pages,
            first_page.total_records
        );

        all_responses.push(first_page);

        // Fetch remaining pages
        for page in 2..=total_pages {
            let response = self.fetch_page(page, MAX_PAGE_SIZE).await?;
            all_responses.push(response);

            if page % 10 == 0 {
                tracing::info!("Progress: {}/{} pages fetched", page, total_pages);
            }
        }

        Ok(all_responses)
    }
}

impl Default for IcdClient {
    fn default() -> Self {
        Self::new()
    }
}
