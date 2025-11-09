use crate::client::CodeSystemClient;
use crate::models::CodeSystem;
use std::sync::Arc;
use tokio::sync::{RwLock, Mutex};

#[derive(Debug, Clone)]
pub enum CacheState {
    Uninitialized,
    Loading,
    Ready,
    Error(String),
}

#[derive(Clone)]
pub struct CodeSystemCache {
    state: Arc<RwLock<CacheState>>,
    data: Arc<RwLock<Vec<serde_json::Value>>>,
    client: Arc<CodeSystemClient>,
    code_system: CodeSystem,
    load_lock: Arc<Mutex<()>>,
}

impl CodeSystemCache {
    pub fn new(client: Arc<CodeSystemClient>, code_system: CodeSystem) -> Self {
        Self {
            state: Arc::new(RwLock::new(CacheState::Uninitialized)),
            data: Arc::new(RwLock::new(Vec::new())),
            client,
            code_system,
            load_lock: Arc::new(Mutex::new(())),
        }
    }

    pub async fn get_state(&self) -> CacheState {
        self.state.read().await.clone()
    }

    pub async fn is_ready(&self) -> bool {
        matches!(*self.state.read().await, CacheState::Ready)
    }

    /// Ensure the cache is loaded, loading it on first request if needed
    pub async fn ensure_loaded(&self) -> Result<(), String> {
        // Fast path: already ready
        {
            let state = self.state.read().await;
            if matches!(*state, CacheState::Ready) {
                return Ok(());
            }
        }

        // Acquire lock to prevent concurrent loads
        let _lock = self.load_lock.lock().await;

        // Check again after acquiring lock (double-check pattern)
        {
            let state = self.state.read().await;
            match *state {
                CacheState::Ready => return Ok(()),
                CacheState::Loading => {
                    // Another task is loading, this shouldn't happen with the lock
                    // but handle it anyway
                    drop(state);
                    return Err("Cache is currently loading".to_string());
                }
                CacheState::Error(ref e) => {
                    let err = e.clone();
                    drop(state);
                    return Err(err);
                }
                CacheState::Uninitialized => {
                    // Drop the read lock before we start loading
                    drop(state);
                }
            }
        }

        // We need to load
        tracing::info!("First request for {}, loading cache", self.code_system);
        self.load_all().await
    }

    pub async fn get_paginated(&self, page_number: u32, page_size: u32) -> Option<(Vec<serde_json::Value>, u32, u32)> {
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

    async fn load_all(&self) -> Result<(), String> {
        tracing::info!("Starting to load all {} codes into cache", self.code_system);

        *self.state.write().await = CacheState::Loading;

        match self.client.fetch_all_codes().await {
            Ok(all_codes) => {
                let total_count = all_codes.len();
                *self.data.write().await = all_codes;
                *self.state.write().await = CacheState::Ready;

                tracing::info!("Successfully loaded {} {} codes into cache", total_count, self.code_system);
                Ok(())
            }
            Err(e) => {
                let error_msg = format!("Failed to load {} codes: {}", self.code_system, e);
                tracing::error!("{}", error_msg);
                *self.state.write().await = CacheState::Error(error_msg.clone());
                Err(error_msg)
            }
        }
    }

    pub async fn refresh(&self) -> Result<(), String> {
        tracing::info!("Refreshing {} cache", self.code_system);

        match self.client.fetch_all_codes().await {
            Ok(all_codes) => {
                let total_count = all_codes.len();

                // Atomic swap - no downtime
                *self.data.write().await = all_codes;
                *self.state.write().await = CacheState::Ready;

                tracing::info!("Successfully refreshed cache with {} {} codes", total_count, self.code_system);
                Ok(())
            }
            Err(e) => {
                let error_msg = format!("Failed to refresh {} cache: {}", self.code_system, e);
                tracing::error!("{}", error_msg);
                // Keep old data, just update state to show error
                Err(error_msg)
            }
        }
    }
}
