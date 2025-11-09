use fat_rust::{
    AppError,
    api::Api,
    client::{CodeFetcher, CodeSystemClient},
    config::Config,
    models::CodeSystem,
    services::CodeSystemCache,
};
use poem::{
    EndpointExt, Route, Server,
    listener::TcpListener,
    middleware::{Cors, Tracing},
};
use poem_openapi::OpenApiService;
use std::collections::HashMap;
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), AppError> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = Config::from_env()?;

    // Create caches for all code systems (lazy loading on first request)
    let mut caches = HashMap::new();

    for code_system in CodeSystem::all() {
        let url = format!("{}/{}", config.fat_api_base_url, code_system.as_api_path());
        let client: Arc<dyn CodeFetcher> = Arc::new(CodeSystemClient::new(url)?);
        let cache = CodeSystemCache::new(client, code_system);
        caches.insert(code_system, cache);
        tracing::info!(
            "Initialized cache for {} (will load on first request)",
            code_system
        );
    }

    // Create API instance
    let api = Api { caches };

    // Create OpenAPI service
    let api_service = OpenApiService::new(api, "FAT Code Systems API", "0.1.0")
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
    tracing::info!(
        "Swagger UI available at http://{}/swagger",
        config.server_addr
    );
    tracing::info!("RapiDoc available at http://{}/rapidoc", config.server_addr);
    tracing::info!("ReDoc available at http://{}/redoc", config.server_addr);
    tracing::info!(
        "OpenAPI spec available at http://{}/spec",
        config.server_addr
    );

    Server::new(TcpListener::bind(config.server_addr))
        .run(app)
        .await?;

    Ok(())
}
