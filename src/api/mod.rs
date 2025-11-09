use poem_openapi::{
    ApiResponse as OaiResponse, Enum, Object, OpenApi,
    param::{Path, Query},
    payload::{Json, PlainText},
};
use std::collections::HashMap;

use crate::models::{self, CodeSystem};
use crate::services::{CacheState, CodeSystemCache};

const DEFAULT_PAGE_SIZE: u32 = 100;
const DEFAULT_MAX_PAGE_SIZE: u32 = 5000;
const OVERRIDE_MAX_PAGE_SIZE: u32 = 20_000;
const DEFAULT_INCLUDE_INACTIVE: bool = false;
const DEFAULT_INCLUDE_ICPC2B: bool = false;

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

#[derive(Enum, Copy, Clone, Debug, Eq, PartialEq, Hash)]
#[oai(rename_all = "lowercase")]
pub enum CodeSystemPath {
    #[oai(rename = "icd10")]
    Icd10,
    #[oai(rename = "icpc2")]
    Icpc2,
    #[oai(rename = "nkpk")]
    Nkpk,
    #[oai(rename = "phbu")]
    Phbu,
    #[oai(rename = "norpat")]
    Norpat,
    #[oai(rename = "anatomisk")]
    Anatomisk,
    #[oai(rename = "nlk")]
    Nlk,
    #[oai(rename = "provemateriale")]
    Provemateriale,
    #[oai(rename = "undersokelsesmetode")]
    Undersokelsesmetode,
    #[oai(rename = "tekstligeresultatverdier")]
    Tekstligeresultatverdier,
}

impl From<CodeSystemPath> for CodeSystem {
    fn from(value: CodeSystemPath) -> Self {
        match value {
            CodeSystemPath::Icd10 => CodeSystem::ICD10,
            CodeSystemPath::Icpc2 => CodeSystem::ICPC2,
            CodeSystemPath::Nkpk => CodeSystem::NKPK,
            CodeSystemPath::Phbu => CodeSystem::PHBU,
            CodeSystemPath::Norpat => CodeSystem::NORPAT,
            CodeSystemPath::Anatomisk => CodeSystem::ANATOMISK,
            CodeSystemPath::Nlk => CodeSystem::NLK,
            CodeSystemPath::Provemateriale => CodeSystem::PROVEMATERIALE,
            CodeSystemPath::Undersokelsesmetode => CodeSystem::UNDERSOKELSESMETODE,
            CodeSystemPath::Tekstligeresultatverdier => CodeSystem::TEKSTLIGERESULTATVERDIER,
        }
    }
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

    /// Get codes for any supported code system (lazy-loads on first request)
    #[oai(path = "/api/:code_system", method = "get")]
    pub async fn get_codes(
        &self,
        Path(code_system): Path<CodeSystemPath>,
        /// Page size (default 100, max 5000 unless override enabled)
        #[oai(name = "page_size")]
        page_size: Query<Option<u32>>,
        /// Page number (1-indexed, default 1)
        #[oai(name = "page_number")]
        page_number: Query<Option<u32>>,
        /// Include inactive codes (default false)
        #[oai(name = "include_inactive")]
        include_inactive: Query<Option<bool>>,
        /// Include ICPC-2 enriched (ICPC2b) codes (ICPC2 only, default false)
        #[oai(name = "include_icpc2b")]
        include_icpc2b: Query<Option<bool>>,
        /// Allow large page sizes (hidden feature flag)
        #[oai(name = "allow_large_page_size")]
        allow_large_page_size: Query<Option<bool>>,
    ) -> GetCodesResponse {
        let allow_large = allow_large_page_size.0.unwrap_or(false);
        let (page_size, page_number) = sanitize_pagination(page_size.0, page_number.0, allow_large);
        let include_inactive = include_inactive.0.unwrap_or(DEFAULT_INCLUDE_INACTIVE);
        let include_icpc2b = include_icpc2b.0.unwrap_or(DEFAULT_INCLUDE_ICPC2B);
        self.handle_code_system_request(
            code_system.into(),
            page_size,
            page_number,
            include_inactive,
            include_icpc2b,
        )
        .await
    }

    /// Force-refresh a cache
    #[oai(path = "/api/:code_system/refresh", method = "post")]
    pub async fn refresh_cache(
        &self,
        Path(code_system): Path<CodeSystemPath>,
    ) -> PlainText<String> {
        self.refresh_code_system(code_system.into()).await
    }
}

impl Api {
    fn get_cache(&self, code_system: CodeSystem) -> Option<&CodeSystemCache> {
        self.caches.get(&code_system)
    }

    async fn handle_code_system_request(
        &self,
        code_system: CodeSystem,
        page_size: u32,
        page_number: u32,
        include_inactive: bool,
        include_icpc2b: bool,
    ) -> GetCodesResponse {
        let cache = match self.get_cache(code_system) {
            Some(cache) => cache,
            None => {
                tracing::error!("Cache not found for {}", code_system);
                return GetCodesResponse::ServiceUnavailable;
            }
        };

        if let Err(e) = cache.ensure_loaded().await {
            tracing::error!("Failed to load cache for {}: {}", code_system, e);
            return GetCodesResponse::ServiceUnavailable;
        }

        match cache.get_state().await {
            CacheState::Ready => {
                self.build_page_response(
                    cache,
                    code_system,
                    page_size,
                    page_number,
                    include_inactive,
                    include_icpc2b,
                )
                .await
            }
            CacheState::Loading | CacheState::Refreshing => {
                tracing::warn!("Cache busy for {}", code_system);
                GetCodesResponse::ServiceUnavailable
            }
            CacheState::Error(msg) => {
                tracing::error!("Cache error for {}: {}", code_system, msg);
                GetCodesResponse::ServiceUnavailable
            }
            CacheState::Uninitialized => {
                tracing::error!("Cache uninitialized for {}", code_system);
                GetCodesResponse::ServiceUnavailable
            }
        }
    }

    async fn build_page_response(
        &self,
        cache: &CodeSystemCache,
        code_system: CodeSystem,
        page_size: u32,
        page_number: u32,
        include_inactive: bool,
        include_icpc2b: bool,
    ) -> GetCodesResponse {
        match cache
            .get_paginated(
                page_number,
                page_size,
                include_inactive,
                include_icpc2b && matches!(code_system, CodeSystem::ICPC2),
            )
            .await
        {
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
                tracing::warn!(
                    "Invalid page request for {}: page {}, size {}",
                    code_system,
                    page_number,
                    page_size
                );
                GetCodesResponse::Ok(Json(models::ApiResponse {
                    data: vec![],
                    total_pages: 0,
                    total_records: 0,
                    page_number,
                    page_size,
                    succeeded: false,
                }))
            }
        }
    }

    async fn refresh_code_system(&self, code_system: CodeSystem) -> PlainText<String> {
        if let Some(cache) = self.get_cache(code_system) {
            match cache.refresh().await {
                Ok(()) => PlainText(format!(
                    "{} cache refresh completed successfully",
                    code_system
                )),
                Err(e) => PlainText(format!("{} cache refresh failed: {}", code_system, e)),
            }
        } else {
            PlainText(format!("{} cache not found", code_system))
        }
    }
}

fn sanitize_pagination(
    page_size: Option<u32>,
    page_number: Option<u32>,
    allow_large_page_size: bool,
) -> (u32, u32) {
    let max_allowed = if allow_large_page_size {
        OVERRIDE_MAX_PAGE_SIZE
    } else {
        DEFAULT_MAX_PAGE_SIZE
    };
    let size = page_size.unwrap_or(DEFAULT_PAGE_SIZE).clamp(1, max_allowed);
    let number = page_number.unwrap_or(1).max(1);
    (size, number)
}
