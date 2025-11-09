use crate::icd_client::IcdClient;
use crate::models::IcdCode;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub enum CacheState {
    Loading,
    Ready,
    Error(String),
}

#[derive(Clone)]
pub struct IcdCache {
    state: Arc<RwLock<CacheState>>,
    data: Arc<RwLock<Vec<IcdCode>>>,
    client: Arc<IcdClient>,
}

impl IcdCache {
    pub fn new(client: Arc<IcdClient>) -> Self {
        Self {
            state: Arc::new(RwLock::new(CacheState::Loading)),
            data: Arc::new(RwLock::new(Vec::new())),
            client,
        }
    }

    pub async fn get_state(&self) -> CacheState {
        self.state.read().await.clone()
    }

    pub async fn is_ready(&self) -> bool {
        matches!(*self.state.read().await, CacheState::Ready)
    }

    pub async fn get_paginated(&self, page_number: u32, page_size: u32) -> Option<(Vec<IcdCode>, u32, u32)> {
        let data = self.data.read().await;
        let total_records = data.len() as u32;

        if total_records == 0 {
            return None;
        }

        let total_pages = (total_records + page_size - 1) / page_size;

        // Validate page number
        if page_number < 1 || page_number > total_pages {
            return None;
        }

        let start_idx = ((page_number - 1) * page_size) as usize;
        let end_idx = (start_idx + page_size as usize).min(total_records as usize);

        let page_data = data[start_idx..end_idx].to_vec();

        Some((page_data, total_pages, total_records))
    }

    pub async fn load_all(&self) -> Result<(), String> {
        tracing::info!("Starting to load all ICD-10 codes into cache");

        *self.state.write().await = CacheState::Loading;

        match self.client.fetch_all_pages().await {
            Ok(responses) => {
                let mut all_codes = Vec::new();
                for response in responses {
                    all_codes.extend(response.data);
                }

                let total_count = all_codes.len();
                *self.data.write().await = all_codes;
                *self.state.write().await = CacheState::Ready;

                tracing::info!("Successfully loaded {} ICD-10 codes into cache", total_count);
                Ok(())
            }
            Err(e) => {
                let error_msg = format!("Failed to load ICD-10 codes: {}", e);
                tracing::error!("{}", error_msg);
                *self.state.write().await = CacheState::Error(error_msg.clone());
                Err(error_msg)
            }
        }
    }

    pub async fn refresh(&self) -> Result<(), String> {
        tracing::info!("Refreshing ICD-10 cache");

        match self.client.fetch_all_pages().await {
            Ok(responses) => {
                let mut all_codes = Vec::new();
                for response in responses {
                    all_codes.extend(response.data);
                }

                let total_count = all_codes.len();

                // Atomic swap - no downtime
                *self.data.write().await = all_codes;
                *self.state.write().await = CacheState::Ready;

                tracing::info!("Successfully refreshed cache with {} ICD-10 codes", total_count);
                Ok(())
            }
            Err(e) => {
                let error_msg = format!("Failed to refresh cache: {}", e);
                tracing::error!("{}", error_msg);
                // Keep old data, just update state to show error
                Err(error_msg)
            }
        }
    }
}
