use axum::{
    extract::State,
    response::Json,
};
use serde_json::Value;
use tracing::{info, instrument};

use crate::models::{MultiSearchRequest, MultiSearchResponse};
use crate::{AppState, error::Result};

/// Multi-search documents in Elasticsearch
/// 
/// Performs multiple search queries in a single request for improved performance.
/// Each search can target different indices and use different query parameters.
#[utoipa::path(
    post,
    path = "/_msearch",
    request_body = Value,
    responses(
        (status = 200, description = "Multi-search results", body = MultiSearchResponse),
        (status = 400, description = "Invalid multi-search request"),
        (status = 500, description = "Multi-search error")
    ),
    tag = "Search"
)]
#[instrument(skip(state))]
pub async fn handle_msearch(
    State(state): State<AppState>,
    Json(payload): Json<Value>,
) -> Result<Json<MultiSearchResponse>> {
    info!("Handling multi-search request");
    
    // Parse the multi-search request
    let msearch_request: MultiSearchRequest = serde_json::from_value(payload)
        .map_err(|e| crate::error::ApiError::bad_request(format!("Invalid multi-search request: {}", e)))?;
    
    info!(
        searches_count = msearch_request.searches.len(),
        "Processing multi-search with {} searches",
        msearch_request.searches.len()
    );
    
    // Forward to orchestrator
    let orchestrator_url = format!("{}/msearch", state.config.orchestrator_url);
    
    let response = state.orchestrator_client
        .post(&orchestrator_url)
        .json(&msearch_request)
        .send()
        .await
        .map_err(|e| crate::error::ApiError::service_unavailable(format!("Orchestrator error: {}", e)))?;
    
    if !response.status().is_success() {
        return Err(crate::error::ApiError::service_unavailable(
            format!("Orchestrator returned status: {}", response.status())
        ));
    }
    
    let msearch_response: MultiSearchResponse = response.json().await
        .map_err(|e| crate::error::ApiError::internal_error(format!("Failed to parse response: {}", e)))?;
    
    info!(
        searches_count = msearch_response.responses.len(),
        took = msearch_response.took,
        "Multi-search completed successfully"
    );
    
    Ok(Json(msearch_response))
}
