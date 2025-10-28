use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::Json,
};
use serde_json::Value;
use tracing::{info, instrument};

use crate::models::{SearchRequest, SearchResponse};
use crate::{AppState, error::Result};

/// Search documents in Elasticsearch
/// 
/// Performs a search query against the specified index using Elasticsearch query DSL.
/// Supports all standard Elasticsearch search parameters including pagination, sorting, and aggregations.
#[instrument(skip(state, _headers))]
pub async fn handle_search(
    State(state): State<AppState>,
    Path(index): Path<Option<String>>,
    _headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Result<Json<SearchResponse>> {
    let index_name = index.unwrap_or_else(|| "_all".to_string());
    
    info!(
        index = %index_name,
        "Handling search request"
    );
    
    // Parse the search request
    let search_request: SearchRequest = serde_json::from_value(payload)
        .map_err(|e| crate::error::ApiError::bad_request(format!("Invalid search request: {}", e)))?;
    
    // Forward to orchestrator
    let orchestrator_url = format!("{}/search/{}", state.config.orchestrator_url, index_name);
    
    let response = state.orchestrator_client
        .post(&orchestrator_url)
        .json(&search_request)
        .send()
        .await
        .map_err(|e| crate::error::ApiError::service_unavailable(format!("Orchestrator error: {}", e)))?;
    
    if !response.status().is_success() {
        return Err(crate::error::ApiError::service_unavailable(
            format!("Orchestrator returned status: {}", response.status())
        ));
    }
    
    let search_response: SearchResponse = response.json().await
        .map_err(|e| crate::error::ApiError::internal_error(format!("Failed to parse response: {}", e)))?;
    
    info!(
        index = %index_name,
        took = search_response.took,
        hits = search_response.hits.total.value,
        "Search completed successfully"
    );
    
    Ok(Json(search_response))
}
