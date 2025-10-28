use axum::{
    extract::State,
    response::Json,
};
use std::collections::HashMap;
use std::time::Instant;

use crate::models::{HealthResponse, ServiceHealth};
use crate::{AppState, error::Result};

/// Health check endpoint
/// 
/// Returns the health status of the API Gateway and all connected services.
/// This endpoint is used for monitoring and load balancer health checks.
#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "Health check successful", body = HealthResponse),
        (status = 503, description = "Service unhealthy")
    ),
    tag = "Health"
)]
pub async fn health_check(State(state): State<AppState>) -> Result<Json<HealthResponse>> {
    let mut services = HashMap::new();
    
    // Check Redis connection
    let redis_start = Instant::now();
    let redis_status = match state.redis_client.get_async_connection().await {
        Ok(_) => "healthy",
        Err(_) => "unhealthy",
    };
    let redis_latency = redis_start.elapsed().as_millis() as u64;
    
    services.insert("redis".to_string(), ServiceHealth {
        status: redis_status.to_string(),
        latency_ms: Some(redis_latency),
        last_check: chrono::Utc::now().to_rfc3339(),
    });
    
    // Check Orchestrator connection
    let orchestrator_start = Instant::now();
    let orchestrator_status = match state.orchestrator_client
        .get(&format!("{}/health", state.config.orchestrator_url))
        .send()
        .await 
    {
        Ok(response) if response.status().is_success() => "healthy",
        _ => "unhealthy",
    };
    let orchestrator_latency = orchestrator_start.elapsed().as_millis() as u64;
    
    services.insert("orchestrator".to_string(), ServiceHealth {
        status: orchestrator_status.to_string(),
        latency_ms: Some(orchestrator_latency),
        last_check: chrono::Utc::now().to_rfc3339(),
    });
    
    // Determine overall status
    let overall_status = if services.values().all(|s| s.status == "healthy") {
        "healthy"
    } else {
        "degraded"
    };
    
    let response = HealthResponse {
        status: overall_status.to_string(),
        timestamp: chrono::Utc::now().to_rfc3339(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        services,
    };
    
    Ok(Json(response))
}

/// Metrics endpoint
/// 
/// Returns Prometheus-formatted metrics for monitoring the API Gateway.
/// This endpoint is used by monitoring systems to collect performance metrics.
#[utoipa::path(
    get,
    path = "/metrics",
    responses(
        (status = 200, description = "Metrics in Prometheus format", content_type = "text/plain")
    ),
    tag = "Health"
)]
pub async fn metrics(State(_state): State<AppState>) -> Result<String> {
    // In a real implementation, this would return Prometheus metrics
    // For now, return a simple metrics format
    let metrics = format!(
        "# HELP api_gateway_requests_total Total number of requests
# TYPE api_gateway_requests_total counter
api_gateway_requests_total{{method=\"GET\",endpoint=\"/health\"}} 1

# HELP api_gateway_request_duration_seconds Request duration in seconds
# TYPE api_gateway_request_duration_seconds histogram
api_gateway_request_duration_seconds_bucket{{le=\"0.1\"}} 1
api_gateway_request_duration_seconds_bucket{{le=\"0.5\"}} 1
api_gateway_request_duration_seconds_bucket{{le=\"1.0\"}} 1
api_gateway_request_duration_seconds_bucket{{le=\"+Inf\"}} 1
api_gateway_request_duration_seconds_sum 0.05
api_gateway_request_duration_seconds_count 1
"
    );
    
    Ok(metrics)
}
