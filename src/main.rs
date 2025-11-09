use fat_rust::{
    api::Api,
    client::IcdClient,
    config::Config,
    services::IcdCache,
};
use poem::{
    listener::TcpListener,
    middleware::{Cors, Tracing},
    EndpointExt, Route, Server,
};
use poem_openapi::OpenApiService;
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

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

    // Load configuration
    let config = Config::from_env();

    // Create ICD client and cache
    let client = Arc::new(IcdClient::new(config.icd_api_url.clone()));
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
        .server(format!("http://{}", config.server_addr));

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

    tracing::info!("Server starting on http://{}", config.server_addr);
    tracing::info!("Swagger UI available at http://{}/swagger", config.server_addr);
    tracing::info!("RapiDoc available at http://{}/rapidoc", config.server_addr);
    tracing::info!("ReDoc available at http://{}/redoc", config.server_addr);
    tracing::info!("OpenAPI spec available at http://{}/spec", config.server_addr);

    Server::new(TcpListener::bind(config.server_addr))
        .run(app)
        .await
        .unwrap();
}
