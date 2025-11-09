use poem_openapi::{
    payload::{Json, PlainText},
    param::Query,
    ApiResponse as OaiResponse,
    Object, OpenApi,
};
use std::collections::HashMap;

use crate::models::{self, CodeSystem};
use crate::services::{CacheState, CodeSystemCache};

#[derive(Debug, Object)]
pub struct HealthResponse {
    /// Status of the service
    pub status: String,
    /// Additional message
    pub message: String,
}

#[derive(OaiResponse)]
pub enum GetCodesResponse {
    /// Successfully retrieved codes
    #[oai(status = 200)]
    Ok(Json<models::ApiResponse>),
    /// Service unavailable - cache is loading
    #[oai(status = 503)]
    ServiceUnavailable,
}

pub struct Api {
    pub caches: HashMap<CodeSystem, CodeSystemCache>,
}

#[OpenApi]
impl Api {
    /// Get health status
    #[oai(path = "/health", method = "get")]
    pub async fn health_check(&self) -> Json<HealthResponse> {
        Json(HealthResponse {
            status: "ok".to_string(),
            message: "Server is running. Code system caches load on first request.".to_string(),
        })
    }

    /// Helper method to get a code system cache
    fn get_cache(&self, code_system: CodeSystem) -> Option<&CodeSystemCache> {
        self.caches.get(&code_system)
    }

    /// Helper method to handle code system requests
    async fn handle_code_system_request(
        &self,
        code_system: CodeSystem,
        page_size: u32,
        page_number: u32,
    ) -> GetCodesResponse {
        let cache = match self.get_cache(code_system) {
            Some(c) => c,
            None => {
                tracing::error!("Cache not found for {:?}", code_system);
                return GetCodesResponse::ServiceUnavailable;
            }
        };

        // Ensure cache is loaded (lazy loading on first request)
        if let Err(e) = cache.ensure_loaded().await {
            tracing::error!("Failed to load cache for {:?}: {}", code_system, e);
            return GetCodesResponse::ServiceUnavailable;
        }

        match cache.get_state().await {
            CacheState::Ready => match cache.get_paginated(page_number, page_size).await {
                Some((data, total_pages, total_records)) => {
                    GetCodesResponse::Ok(Json(models::ApiResponse {
                        data,
                        total_pages,
                        total_records,
                        page_number,
                        page_size,
                        succeeded: true,
                    }))
                }
                None => {
                    tracing::warn!("Invalid page request for {:?}: page {}, size {}", code_system, page_number, page_size);
                    GetCodesResponse::Ok(Json(models::ApiResponse {
                        data: vec![],
                        total_pages: 0,
                        total_records: 0,
                        page_number,
                        page_size,
                        succeeded: false,
                    }))
                }
            },
            CacheState::Loading => {
                tracing::warn!("Cache still loading for {:?}", code_system);
                GetCodesResponse::ServiceUnavailable
            }
            CacheState::Error(msg) => {
                tracing::error!("Cache error for {:?}: {}", code_system, msg);
                GetCodesResponse::ServiceUnavailable
            }
            CacheState::Uninitialized => {
                tracing::error!("Cache uninitialized for {:?} (should not happen)", code_system);
                GetCodesResponse::ServiceUnavailable
            }
        }
    }

    /// Get ICD-10 codes with pagination from cache
    ///
    /// Serves ICD-10 codes from in-memory cache with custom pagination.
    /// Cache loads automatically on first request.
    #[oai(path = "/api/icd10", method = "get")]
    pub async fn get_icd10_codes(
        &self,
        /// Page size (max 20000, default 100)
        page_size: Query<Option<u32>>,
        /// Page number (1-indexed, default 1)
        page_number: Query<Option<u32>>,
    ) -> GetCodesResponse {
        let page_size = page_size.0.unwrap_or(100).min(20000);
        let page_number = page_number.0.unwrap_or(1);
        self.handle_code_system_request(CodeSystem::ICD10, page_size, page_number).await
    }

    /// Refresh the ICD-10 cache
    #[oai(path = "/api/icd10/refresh", method = "post")]
    pub async fn refresh_icd10_cache(&self) -> PlainText<String> {
        if let Some(cache) = self.get_cache(CodeSystem::ICD10) {
            match cache.refresh().await {
                Ok(()) => PlainText("ICD-10 cache refresh completed successfully".to_string()),
                Err(e) => PlainText(format!("ICD-10 cache refresh failed: {}", e)),
            }
        } else {
            PlainText("ICD-10 cache not found".to_string())
        }
    }

    /// Get ICPC-2 codes with pagination from cache
    #[oai(path = "/api/icpc2", method = "get")]
    pub async fn get_icpc2_codes(
        &self,
        page_size: Query<Option<u32>>,
        page_number: Query<Option<u32>>,
    ) -> GetCodesResponse {
        let page_size = page_size.0.unwrap_or(100).min(20000);
        let page_number = page_number.0.unwrap_or(1);
        self.handle_code_system_request(CodeSystem::ICPC2, page_size, page_number).await
    }

    /// Refresh the ICPC-2 cache
    #[oai(path = "/api/icpc2/refresh", method = "post")]
    pub async fn refresh_icpc2_cache(&self) -> PlainText<String> {
        if let Some(cache) = self.get_cache(CodeSystem::ICPC2) {
            match cache.refresh().await {
                Ok(()) => PlainText("ICPC-2 cache refresh completed successfully".to_string()),
                Err(e) => PlainText(format!("ICPC-2 cache refresh failed: {}", e)),
            }
        } else {
            PlainText("ICPC-2 cache not found".to_string())
        }
    }

    /// Get NKPK codes with pagination from cache
    #[oai(path = "/api/nkpk", method = "get")]
    pub async fn get_nkpk_codes(
        &self,
        page_size: Query<Option<u32>>,
        page_number: Query<Option<u32>>,
    ) -> GetCodesResponse {
        let page_size = page_size.0.unwrap_or(100).min(20000);
        let page_number = page_number.0.unwrap_or(1);
        self.handle_code_system_request(CodeSystem::NKPK, page_size, page_number).await
    }

    /// Refresh the NKPK cache
    #[oai(path = "/api/nkpk/refresh", method = "post")]
    pub async fn refresh_nkpk_cache(&self) -> PlainText<String> {
        if let Some(cache) = self.get_cache(CodeSystem::NKPK) {
            match cache.refresh().await {
                Ok(()) => PlainText("NKPK cache refresh completed successfully".to_string()),
                Err(e) => PlainText(format!("NKPK cache refresh failed: {}", e)),
            }
        } else {
            PlainText("NKPK cache not found".to_string())
        }
    }

    /// Get PHBU codes with pagination from cache
    #[oai(path = "/api/phbu", method = "get")]
    pub async fn get_phbu_codes(
        &self,
        page_size: Query<Option<u32>>,
        page_number: Query<Option<u32>>,
    ) -> GetCodesResponse {
        let page_size = page_size.0.unwrap_or(100).min(20000);
        let page_number = page_number.0.unwrap_or(1);
        self.handle_code_system_request(CodeSystem::PHBU, page_size, page_number).await
    }

    /// Refresh the PHBU cache
    #[oai(path = "/api/phbu/refresh", method = "post")]
    pub async fn refresh_phbu_cache(&self) -> PlainText<String> {
        if let Some(cache) = self.get_cache(CodeSystem::PHBU) {
            match cache.refresh().await {
                Ok(()) => PlainText("PHBU cache refresh completed successfully".to_string()),
                Err(e) => PlainText(format!("PHBU cache refresh failed: {}", e)),
            }
        } else {
            PlainText("PHBU cache not found".to_string())
        }
    }

    /// Get NORPAT codes with pagination from cache
    #[oai(path = "/api/norpat", method = "get")]
    pub async fn get_norpat_codes(
        &self,
        page_size: Query<Option<u32>>,
        page_number: Query<Option<u32>>,
    ) -> GetCodesResponse {
        let page_size = page_size.0.unwrap_or(100).min(20000);
        let page_number = page_number.0.unwrap_or(1);
        self.handle_code_system_request(CodeSystem::NORPAT, page_size, page_number).await
    }

    /// Refresh the NORPAT cache
    #[oai(path = "/api/norpat/refresh", method = "post")]
    pub async fn refresh_norpat_cache(&self) -> PlainText<String> {
        if let Some(cache) = self.get_cache(CodeSystem::NORPAT) {
            match cache.refresh().await {
                Ok(()) => PlainText("NORPAT cache refresh completed successfully".to_string()),
                Err(e) => PlainText(format!("NORPAT cache refresh failed: {}", e)),
            }
        } else {
            PlainText("NORPAT cache not found".to_string())
        }
    }

    /// Get ANATOMISK codes with pagination from cache
    #[oai(path = "/api/anatomisk", method = "get")]
    pub async fn get_anatomisk_codes(
        &self,
        page_size: Query<Option<u32>>,
        page_number: Query<Option<u32>>,
    ) -> GetCodesResponse {
        let page_size = page_size.0.unwrap_or(100).min(20000);
        let page_number = page_number.0.unwrap_or(1);
        self.handle_code_system_request(CodeSystem::ANATOMISK, page_size, page_number).await
    }

    /// Refresh the ANATOMISK cache
    #[oai(path = "/api/anatomisk/refresh", method = "post")]
    pub async fn refresh_anatomisk_cache(&self) -> PlainText<String> {
        if let Some(cache) = self.get_cache(CodeSystem::ANATOMISK) {
            match cache.refresh().await {
                Ok(()) => PlainText("ANATOMISK cache refresh completed successfully".to_string()),
                Err(e) => PlainText(format!("ANATOMISK cache refresh failed: {}", e)),
            }
        } else {
            PlainText("ANATOMISK cache not found".to_string())
        }
    }

    /// Get NLK codes with pagination from cache
    #[oai(path = "/api/nlk", method = "get")]
    pub async fn get_nlk_codes(
        &self,
        page_size: Query<Option<u32>>,
        page_number: Query<Option<u32>>,
    ) -> GetCodesResponse {
        let page_size = page_size.0.unwrap_or(100).min(20000);
        let page_number = page_number.0.unwrap_or(1);
        self.handle_code_system_request(CodeSystem::NLK, page_size, page_number).await
    }

    /// Refresh the NLK cache
    #[oai(path = "/api/nlk/refresh", method = "post")]
    pub async fn refresh_nlk_cache(&self) -> PlainText<String> {
        if let Some(cache) = self.get_cache(CodeSystem::NLK) {
            match cache.refresh().await {
                Ok(()) => PlainText("NLK cache refresh completed successfully".to_string()),
                Err(e) => PlainText(format!("NLK cache refresh failed: {}", e)),
            }
        } else {
            PlainText("NLK cache not found".to_string())
        }
    }

    /// Get PROVEMATERIALE codes with pagination from cache
    #[oai(path = "/api/provemateriale", method = "get")]
    pub async fn get_provemateriale_codes(
        &self,
        page_size: Query<Option<u32>>,
        page_number: Query<Option<u32>>,
    ) -> GetCodesResponse {
        let page_size = page_size.0.unwrap_or(100).min(20000);
        let page_number = page_number.0.unwrap_or(1);
        self.handle_code_system_request(CodeSystem::PROVEMATERIALE, page_size, page_number).await
    }

    /// Refresh the PROVEMATERIALE cache
    #[oai(path = "/api/provemateriale/refresh", method = "post")]
    pub async fn refresh_provemateriale_cache(&self) -> PlainText<String> {
        if let Some(cache) = self.get_cache(CodeSystem::PROVEMATERIALE) {
            match cache.refresh().await {
                Ok(()) => PlainText("PROVEMATERIALE cache refresh completed successfully".to_string()),
                Err(e) => PlainText(format!("PROVEMATERIALE cache refresh failed: {}", e)),
            }
        } else {
            PlainText("PROVEMATERIALE cache not found".to_string())
        }
    }

    /// Get UNDERSOKELSESMETODE codes with pagination from cache
    #[oai(path = "/api/undersokelsesmetode", method = "get")]
    pub async fn get_undersokelsesmetode_codes(
        &self,
        page_size: Query<Option<u32>>,
        page_number: Query<Option<u32>>,
    ) -> GetCodesResponse {
        let page_size = page_size.0.unwrap_or(100).min(20000);
        let page_number = page_number.0.unwrap_or(1);
        self.handle_code_system_request(CodeSystem::UNDERSOKELSESMETODE, page_size, page_number).await
    }

    /// Refresh the UNDERSOKELSESMETODE cache
    #[oai(path = "/api/undersokelsesmetode/refresh", method = "post")]
    pub async fn refresh_undersokelsesmetode_cache(&self) -> PlainText<String> {
        if let Some(cache) = self.get_cache(CodeSystem::UNDERSOKELSESMETODE) {
            match cache.refresh().await {
                Ok(()) => PlainText("UNDERSOKELSESMETODE cache refresh completed successfully".to_string()),
                Err(e) => PlainText(format!("UNDERSOKELSESMETODE cache refresh failed: {}", e)),
            }
        } else {
            PlainText("UNDERSOKELSESMETODE cache not found".to_string())
        }
    }

    /// Get TEKSTLIGERESULTATVERDIER codes with pagination from cache
    #[oai(path = "/api/tekstligeresultatverdier", method = "get")]
    pub async fn get_tekstligeresultatverdier_codes(
        &self,
        page_size: Query<Option<u32>>,
        page_number: Query<Option<u32>>,
    ) -> GetCodesResponse {
        let page_size = page_size.0.unwrap_or(100).min(20000);
        let page_number = page_number.0.unwrap_or(1);
        self.handle_code_system_request(CodeSystem::TEKSTLIGERESULTATVERDIER, page_size, page_number).await
    }

    /// Refresh the TEKSTLIGERESULTATVERDIER cache
    #[oai(path = "/api/tekstligeresultatverdier/refresh", method = "post")]
    pub async fn refresh_tekstligeresultatverdier_cache(&self) -> PlainText<String> {
        if let Some(cache) = self.get_cache(CodeSystem::TEKSTLIGERESULTATVERDIER) {
            match cache.refresh().await {
                Ok(()) => PlainText("TEKSTLIGERESULTATVERDIER cache refresh completed successfully".to_string()),
                Err(e) => PlainText(format!("TEKSTLIGERESULTATVERDIER cache refresh failed: {}", e)),
            }
        } else {
            PlainText("TEKSTLIGERESULTATVERDIER cache not found".to_string())
        }
    }
}
