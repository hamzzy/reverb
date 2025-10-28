use axum::{
    extract::State,
    response::Json,
    routing::{get, post, put, delete},
    Router,
};
use tower::ServiceBuilder;
use tower_http::{
    cors::CorsLayer,
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod config;
mod error;
mod handlers;
// mod middleware;
mod models;
mod openapi;

use config::Config;
use error::ApiError;
use handlers::{health, search, msearch, bulk, index_management};
use api_gateway::{AppState, config::Config as LibConfig};
use openapi::ApiDoc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "api_gateway=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = Config::from_env()?;
    tracing::info!("Configuration loaded successfully");

    // Initialize application state
    let lib_config = LibConfig::from_env()?;
    let app_state = AppState::new(lib_config).await?;
    tracing::info!("Application state initialized");

    // Setup middleware stack
    let middleware = ServiceBuilder::new()
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive());

    // Build routes
    let app = Router::new()
        // Elasticsearch-compatible endpoints
        .route("/:index/_search", post(search::handle_search))
        .route("/_search", post(search::handle_search))
        .route("/:index/_msearch", post(msearch::handle_msearch))
        .route("/_msearch", post(msearch::handle_msearch))
        .route("/_bulk", post(bulk::handle_bulk))
        .route("/:index/_bulk", post(bulk::handle_bulk))
        
        // Index management endpoints
        .route("/:index", post(index_management::create_index))
        .route("/:index", put(index_management::update_index))
        .route("/:index", delete(index_management::delete_index))
        .route("/:index", get(index_management::get_index))
        .route("/_cat/indices", get(index_management::list_indices))
        
        // Health and metrics
        .route("/health", get(health::health_check))
        .route("/metrics", get(health::metrics))
        
        // API Documentation
        .merge(SwaggerUi::new("/swagger-ui")
            .url("/api-docs/openapi.json", ApiDoc::openapi()))
        
        // Debug endpoints (only in development)
        .route("/debug/config", get(debug_config))
        
        .layer(middleware)
        .with_state(app_state);

    // Start server
    let listener = tokio::net::TcpListener::bind(&config.bind_address).await?;
    tracing::info!("API Gateway listening on {}", config.bind_address);
    
    axum::serve(listener, app).await?;
    
    Ok(())
}

// Debug endpoint to show configuration (development only)
async fn debug_config(State(state): State<AppState>) -> Result<Json<serde_json::Value>, ApiError> {
    if !state.config.debug_mode {
        return Err(ApiError::NotFound("Debug endpoint not available".to_string()));
    }
    
    let config_json = serde_json::to_value(&state.config)
        .map_err(|e| ApiError::InternalError(format!("Failed to serialize config: {}", e)))?;
    
    Ok(Json(config_json))
}