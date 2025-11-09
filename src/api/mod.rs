use poem_openapi::{
    payload::{Json, PlainText},
    param::Query,
    ApiResponse as OaiResponse,
    Object, OpenApi,
};

use crate::models;
use crate::services::{CacheState, IcdCache};

#[derive(Debug, Object)]
pub struct HealthResponse {
    /// Status of the service
    pub status: String,
    /// Additional message
    pub message: String,
}

#[derive(OaiResponse)]
pub enum GetIcdCodesResponse {
    /// Successfully retrieved ICD-10 codes
    #[oai(status = 200)]
    Ok(Json<models::ApiResponse>),
    /// Service unavailable - cache is loading
    #[oai(status = 503)]
    ServiceUnavailable,
}

pub struct Api {
    pub cache: IcdCache,
}

#[OpenApi]
impl Api {
    /// Get health status
    #[oai(path = "/health", method = "get")]
    pub async fn health_check(&self) -> Json<HealthResponse> {
        let cache_ready = self.cache.is_ready().await;
        Json(HealthResponse {
            status: if cache_ready {
                "ok".to_string()
            } else {
                "loading".to_string()
            },
            message: if cache_ready {
                "Server is running and cache is ready".to_string()
            } else {
                "Server is running, cache is loading".to_string()
            },
        })
    }

    /// Get ICD-10 codes with pagination from cache
    ///
    /// Serves ICD-10 codes from in-memory cache with custom pagination.
    /// Returns 503 Service Unavailable if cache is still loading.
    #[oai(path = "/api/icd10", method = "get")]
    pub async fn get_icd_codes(
        &self,
        /// Page size (max 5000, default 100)
        page_size: Query<Option<u32>>,
        /// Page number (1-indexed, default 1)
        page_number: Query<Option<u32>>,
    ) -> GetIcdCodesResponse {
        let page_size = page_size.0.unwrap_or(100).min(5000);
        let page_number = page_number.0.unwrap_or(1);

        match self.cache.get_state().await {
            CacheState::Loading => {
                tracing::warn!("Request received while cache is still loading");
                GetIcdCodesResponse::ServiceUnavailable
            }
            CacheState::Error(msg) => {
                tracing::error!("Cache error: {}", msg);
                GetIcdCodesResponse::ServiceUnavailable
            }
            CacheState::Ready => match self.cache.get_paginated(page_number, page_size).await {
                Some((data, total_pages, total_records)) => {
                    GetIcdCodesResponse::Ok(Json(models::ApiResponse {
                        data,
                        total_pages,
                        total_records,
                        page_number,
                        page_size,
                        succeeded: true,
                    }))
                }
                None => {
                    tracing::warn!("Invalid page request: page {}, size {}", page_number, page_size);
                    GetIcdCodesResponse::Ok(Json(models::ApiResponse {
                        data: vec![],
                        total_pages: 0,
                        total_records: 0,
                        page_number,
                        page_size,
                        succeeded: false,
                    }))
                }
            },
        }
    }

    /// Refresh the ICD-10 cache
    ///
    /// Reloads all ICD-10 codes from the upstream API without service downtime.
    /// The cache is updated atomically once all data is loaded.
    #[oai(path = "/api/icd10/refresh", method = "post")]
    pub async fn refresh_cache(&self) -> PlainText<String> {
        tracing::info!("Cache refresh requested");

        match self.cache.refresh().await {
            Ok(()) => PlainText("Cache refresh completed successfully".to_string()),
            Err(e) => PlainText(format!("Cache refresh failed: {}", e)),
        }
    }
}
