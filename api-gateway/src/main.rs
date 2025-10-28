use axum::{Router, routing::{post, get}};
use tower_http::trace::TraceLayer;
use tower::ServiceBuilder;
use tracing_subscriber;

mod handlers;
mod middleware;
mod models;
mod config;
mod error;

use config::Config;
use error::AppError;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .json()
        .init();

    // Load configuration
    let config = Config::from_env()?;

    // Setup middleware stack
    let middleware = ServiceBuilder::new()
        .layer(TraceLayer::new_for_http())
        .layer(middleware::auth::AuthLayer::new(config.clone()))
        .layer(middleware::rate_limit::RateLimitLayer::new(config.clone()));

    // Build routes
    let app = Router::new()
        .route("/:index/_search", post(handlers::search::search))
        .route("/_search", post(handlers::search::search))
        .route("/:index/_msearch", post(handlers::msearch::msearch))
        .route("/_bulk", post(handlers::bulk::bulk))
        .route("/health", get(handlers::health::health))
        .layer(middleware)
        .with_state(config);

    // Start server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:9200").await?;
    tracing::info!("API Gateway listening on 0.0.0.0:9200");
    axum::serve(listener, app).await?;

    Ok(())
}