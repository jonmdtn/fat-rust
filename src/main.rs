pub mod models;
pub mod icd_client;

use poem::{
    listener::TcpListener,
    middleware::{Cors, Tracing},
    EndpointExt, Route, Server,
};
use poem_openapi::{payload::Json, OpenApi, OpenApiService, Object, param::Query};
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::icd_client::IcdClient;
use crate::models::ApiResponse;

#[derive(Debug, Object)]
struct HealthResponse {
    /// Status of the service
    status: String,
    /// Additional message
    message: String,
}

struct Api {
    icd_client: Arc<IcdClient>,
}

#[OpenApi]
impl Api {
    /// Get health status
    #[oai(path = "/health", method = "get")]
    async fn health_check(&self) -> Json<HealthResponse> {
        tracing::info!("Health check endpoint called");
        Json(HealthResponse {
            status: "ok".to_string(),
            message: "Server is running".to_string(),
        })
    }

    /// Get ICD-10 codes with pagination
    ///
    /// Fetches ICD-10 codes from the Norwegian Health Directorate API.
    /// All codes include inactive codes (includeInactive=true is always set).
    #[oai(path = "/api/icd10", method = "get")]
    async fn get_icd_codes(
        &self,
        /// Page size (max 5000, default 100)
        page_size: Query<Option<u32>>,
        /// Page number (1-indexed, default 1)
        page_number: Query<Option<u32>>,
    ) -> poem_openapi::payload::Json<ApiResponse> {
        let page_size = page_size.0.unwrap_or(100).min(5000);
        let page_number = page_number.0.unwrap_or(1);

        tracing::info!(
            "Fetching ICD codes: page {}, size {}",
            page_number,
            page_size
        );

        match self.icd_client.fetch_page(page_number, page_size).await {
            Ok(response) => Json(response),
            Err(e) => {
                tracing::error!("Failed to fetch ICD codes: {}", e);
                // Return empty response on error
                Json(ApiResponse {
                    data: vec![],
                    total_pages: 0,
                    total_records: 0,
                    page_number: 0,
                    page_size: 0,
                    succeeded: false,
                })
            }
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

    // Create API instance with ICD client
    let api = Api {
        icd_client: Arc::new(IcdClient::new()),
    };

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
