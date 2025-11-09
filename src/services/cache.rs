use crate::client::CodeFetcher;
use crate::models::{Code, CodeSystem};
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};

#[derive(Debug, Clone)]
pub enum CacheState {
    Uninitialized,
    Loading,
    Refreshing,
    Ready,
    Error(String),
}

#[derive(Clone)]
pub struct CodeSystemCache {
    state: Arc<RwLock<CacheState>>,
    data: Arc<RwLock<Vec<Code>>>,
    client: Arc<dyn CodeFetcher>,
    code_system: CodeSystem,
    load_lock: Arc<Mutex<()>>,
}

impl CodeSystemCache {
    pub fn new(client: Arc<dyn CodeFetcher>, code_system: CodeSystem) -> Self {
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
            if matches!(*state, CacheState::Ready) {
                return Ok(());
            }
            if let CacheState::Error(e) = &*state {
                return Err(e.clone());
            }
        }

        // We need to load
        tracing::info!("First request for {}, loading cache", self.code_system);
        self.fetch_into_cache(CachePhase::Initial).await
    }

    pub async fn get_paginated(
        &self,
        page_number: u32,
        page_size: u32,
        include_inactive: bool,
        include_icpc2b: bool,
    ) -> Option<(Vec<serde_json::Value>, u32, u32)> {
        let data = self.data.read().await;
        let filtered: Vec<&Code> = data
            .iter()
            .filter(|code| include_inactive || code.is_active())
            .filter(|code| {
                if self.code_system == CodeSystem::ICPC2 && !include_icpc2b {
                    code.is_icpc2_enriched().map(|flag| !flag).unwrap_or(true)
                } else {
                    true
                }
            })
            .collect();
        let total_records = filtered.len() as u32;

        if total_records == 0 {
            if page_number == 1 {
                return Some((Vec::new(), 1, 0));
            }
            return None;
        }

        let total_pages = ((total_records + page_size - 1) / page_size).max(1);

        // Validate page number
        if page_number < 1 || page_number > total_pages {
            return None;
        }

        let start_idx = ((page_number - 1) * page_size) as usize;
        let end_idx = (start_idx + page_size as usize).min(filtered.len());

        let page_slice = &filtered[start_idx..end_idx];
        let page_data = page_slice.iter().map(|code| code.to_value()).collect();

        Some((page_data, total_pages, total_records))
    }

    pub async fn refresh(&self) -> Result<(), String> {
        tracing::info!("Refreshing {} cache", self.code_system);
        let _lock = self.load_lock.lock().await;
        self.fetch_into_cache(CachePhase::Refresh).await
    }

    async fn fetch_into_cache(&self, phase: CachePhase) -> Result<(), String> {
        let mut state = self.state.write().await;
        *state = phase.start_state();
        drop(state);

        match self.client.fetch_all_codes().await {
            Ok(raw_codes) => match self.code_system.deserialize_records(raw_codes) {
                Ok(typed_codes) => {
                    let total_count = typed_codes.len() as u32;
                    *self.data.write().await = typed_codes;
                    *self.state.write().await = CacheState::Ready;
                    tracing::info!(
                        "Successfully loaded {} {} codes into cache",
                        total_count,
                        self.code_system
                    );
                    Ok(())
                }
                Err(e) => {
                    let error_msg =
                        format!("Failed to deserialize {} codes: {}", self.code_system, e);
                    tracing::error!("{}", error_msg);
                    *self.state.write().await = CacheState::Error(error_msg.clone());
                    Err(error_msg)
                }
            },
            Err(e) => {
                let error_msg = format!("Failed to load {} codes: {}", self.code_system, e);
                tracing::error!("{}", error_msg);
                *self.state.write().await = CacheState::Error(error_msg.clone());
                Err(error_msg)
            }
        }
    }
}

#[derive(Copy, Clone, Debug)]
enum CachePhase {
    Initial,
    Refresh,
}

impl CachePhase {
    fn start_state(self) -> CacheState {
        match self {
            CachePhase::Initial => CacheState::Loading,
            CachePhase::Refresh => CacheState::Refreshing,
        }
    }
}
