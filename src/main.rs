pub mod models;
pub mod icd_client;
pub mod cache;

use poem::{
    listener::TcpListener,
    middleware::{Cors, Tracing},
    EndpointExt, Route, Server,
};
use poem_openapi::{
    payload::Json,
    OpenApi,
    OpenApiService,
    Object,
    param::Query,
    payload::PlainText,
    ApiResponse as OaiResponse,
};
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::cache::{IcdCache, CacheState};
use crate::icd_client::IcdClient;

#[derive(Debug, Object)]
struct HealthResponse {
    /// Status of the service
    status: String,
    /// Additional message
    message: String,
}

#[derive(OaiResponse)]
enum GetIcdCodesResponse {
    /// Successfully retrieved ICD-10 codes
    #[oai(status = 200)]
    Ok(Json<crate::models::ApiResponse>),
    /// Service unavailable - cache is loading
    #[oai(status = 503)]
    ServiceUnavailable,
}

struct Api {
    cache: IcdCache,
}

#[OpenApi]
impl Api {
    /// Get health status
    #[oai(path = "/health", method = "get")]
    async fn health_check(&self) -> Json<HealthResponse> {
        tracing::info!("Health check endpoint called");
        let cache_ready = self.cache.is_ready().await;
        Json(HealthResponse {
            status: if cache_ready { "ok".to_string() } else { "loading".to_string() },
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
    async fn get_icd_codes(
        &self,
        /// Page size (max 5000, default 100)
        page_size: Query<Option<u32>>,
        /// Page number (1-indexed, default 1)
        page_number: Query<Option<u32>>,
    ) -> GetIcdCodesResponse {
        let page_size = page_size.0.unwrap_or(100).min(5000);
        let page_number = page_number.0.unwrap_or(1);

        // Check cache state
        match self.cache.get_state().await {
            CacheState::Loading => {
                tracing::warn!("Request received while cache is still loading");
                GetIcdCodesResponse::ServiceUnavailable
            }
            CacheState::Error(msg) => {
                tracing::error!("Cache error: {}", msg);
                GetIcdCodesResponse::ServiceUnavailable
            }
            CacheState::Ready => {
                tracing::debug!("Serving ICD codes from cache: page {}, size {}", page_number, page_size);

                match self.cache.get_paginated(page_number, page_size).await {
                    Some((data, total_pages, total_records)) => {
                        GetIcdCodesResponse::Ok(Json(crate::models::ApiResponse {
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
                        GetIcdCodesResponse::Ok(Json(crate::models::ApiResponse {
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
        }
    }

    /// Refresh the ICD-10 cache
    ///
    /// Reloads all ICD-10 codes from the upstream API without service downtime.
    /// The cache is updated atomically once all data is loaded.
    #[oai(path = "/api/icd10/refresh", method = "post")]
    async fn refresh_cache(&self) -> PlainText<String> {
        tracing::info!("Cache refresh requested");

        match self.cache.refresh().await {
            Ok(()) => PlainText("Cache refresh completed successfully".to_string()),
            Err(e) => PlainText(format!("Cache refresh failed: {}", e)),
        }
    }
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Create ICD client and cache
    let client = Arc::new(IcdClient::new());
    let cache = IcdCache::new(client);

    // Start background task to load cache
    let cache_clone = cache.clone();
    tokio::spawn(async move {
        if let Err(e) = cache_clone.load_all().await {
            tracing::error!("Failed to load cache on startup: {}", e);
        }
    });

    // Create API instance
    let api = Api { cache };

    // Create OpenAPI service
    let api_service = OpenApiService::new(api, "ICD-10 API", "0.1.0")
        .server("http://localhost:3000");

    // Get the OpenAPI spec endpoints
    let ui = api_service.swagger_ui();
    let rapidoc = api_service.rapidoc();
    let redoc = api_service.redoc();
    let spec = api_service.spec_endpoint();

    // Build application with routes
    let app = Route::new()
        .nest("/", api_service)
        .nest("/swagger", ui)
        .nest("/rapidoc", rapidoc)
        .nest("/redoc", redoc)
        .nest("/spec", spec)
        .with(Cors::new())
        .with(Tracing);

    tracing::info!("Server starting on http://0.0.0.0:3000");
    tracing::info!("Swagger UI available at http://localhost:3000/swagger");
    tracing::info!("RapiDoc available at http://localhost:3000/rapidoc");
    tracing::info!("ReDoc available at http://localhost:3000/redoc");
    tracing::info!("OpenAPI spec available at http://localhost:3000/spec");

    Server::new(TcpListener::bind("0.0.0.0:3000"))
        .run(app)
        .await
        .unwrap();
}
