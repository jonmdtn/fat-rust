pub mod models;
pub mod icd_client;

use axum::{
    extract::Query,
    routing::get,
    Router,
    Json,
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tower_http::{
    cors::CorsLayer,
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::icd_client::IcdClient;
use crate::models::ApiResponse;

#[derive(Serialize, Deserialize)]
struct HealthResponse {
    status: String,
    message: String,
}

async fn health_check() -> Json<HealthResponse> {
    tracing::info!("Health check endpoint called");
    Json(HealthResponse {
        status: "ok".to_string(),
        message: "Server is running".to_string(),
    })
}

async fn hello() -> &'static str {
    tracing::info!("Hello endpoint called");
    "Hello, World!"
}

#[derive(Deserialize)]
struct IcdQueryParams {
    #[serde(default = "default_page_size")]
    page_size: u32,
    #[serde(default = "default_page_number")]
    page_number: u32,
}

fn default_page_size() -> u32 {
    100
}

fn default_page_number() -> u32 {
    1
}

#[derive(Clone)]
struct AppState {
    icd_client: Arc<IcdClient>,
}

async fn get_icd_codes(
    axum::extract::State(state): axum::extract::State<AppState>,
    Query(params): Query<IcdQueryParams>,
) -> Result<Json<ApiResponse>, StatusCode> {
    let page_size = params.page_size.min(5000); // Cap at max 5000

    tracing::info!(
        "Fetching ICD codes: page {}, size {}",
        params.page_number,
        page_size
    );

    match state.icd_client.fetch_page(params.page_number, page_size).await {
        Ok(response) => Ok(Json(response)),
        Err(e) => {
            tracing::error!("Failed to fetch ICD codes: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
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

    // Create shared state
    let state = AppState {
        icd_client: Arc::new(IcdClient::new()),
    };

    // Build our application with routes
    let app = Router::new()
        .route("/", get(hello))
        .route("/health", get(health_check))
        .route("/api/icd10", get(get_icd_codes))
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive());

    // Run the server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();

    tracing::info!("Server listening on {}", listener.local_addr().unwrap());

    axum::serve(listener, app)
        .await
        .unwrap();
}
