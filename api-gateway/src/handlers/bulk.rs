use axum::{
    extract::{Path, State},
    response::Json,
};
use serde_json::Value;
use tracing::{info, instrument};

use crate::models::{BulkRequest, BulkResponse};
use crate::{AppState, error::Result};

/// Bulk operations on Elasticsearch documents
/// 
/// Performs multiple document operations (index, create, update, delete) in a single request.
/// This is more efficient than performing individual operations for large datasets.
#[instrument(skip(state))]
pub async fn handle_bulk(
    State(state): State<AppState>,
    Path(index): Path<Option<String>>,
    Json(payload): Json<Value>,
) -> Result<Json<BulkResponse>> {
    let index_name = index.unwrap_or_else(|| "_all".to_string());
    
    info!(
        index = %index_name,
        "Handling bulk request"
    );
    
    // Parse the bulk request
    let bulk_request: BulkRequest = serde_json::from_value(payload)
        .map_err(|e| crate::error::ApiError::bad_request(format!("Invalid bulk request: {}", e)))?;
    
    info!(
        index = %index_name,
        actions_count = bulk_request.actions.len(),
        "Processing bulk request with {} actions",
        bulk_request.actions.len()
    );
    
    // Forward to orchestrator
    let orchestrator_url = format!("{}/bulk/{}", state.config.orchestrator_url, index_name);
    
    let response = state.orchestrator_client
        .post(&orchestrator_url)
        .json(&bulk_request)
        .send()
        .await
        .map_err(|e| crate::error::ApiError::service_unavailable(format!("Orchestrator error: {}", e)))?;
    
    if !response.status().is_success() {
        return Err(crate::error::ApiError::service_unavailable(
            format!("Orchestrator returned status: {}", response.status())
        ));
    }
    
    let bulk_response: BulkResponse = response.json().await
        .map_err(|e| crate::error::ApiError::internal_error(format!("Failed to parse response: {}", e)))?;
    
    info!(
        index = %index_name,
        actions_count = bulk_request.actions.len(),
        took = bulk_response.took,
        errors = bulk_response.errors,
        "Bulk request completed successfully"
    );
    
    Ok(Json(bulk_response))
}
