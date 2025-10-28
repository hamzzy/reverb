use axum::{
    extract::{Path, State},
    response::Json,
};
use serde_json::Value;
use tracing::{info, instrument};

use crate::models::{CreateIndexRequest, IndexInfo};
use crate::{AppState, error::Result};

/// Create a new Elasticsearch index
/// 
/// Creates a new index with the specified name, settings, and mappings.
/// This endpoint allows you to define custom index configurations.
#[utoipa::path(
    put,
    path = "/{index}",
    params(
        ("index" = String, Path, description = "Elasticsearch index name")
    ),
    request_body = Value,
    responses(
        (status = 200, description = "Index created successfully"),
        (status = 400, description = "Invalid index configuration"),
        (status = 409, description = "Index already exists"),
        (status = 500, description = "Index creation error")
    ),
    tag = "Index Management"
)]
#[instrument(skip(state))]
pub async fn create_index(
    State(state): State<AppState>,
    Path(index): Path<String>,
    Json(payload): Json<Value>,
) -> Result<Json<Value>> {
    info!(index = %index, "Creating index");
    
    // Parse the create index request
    let create_request: CreateIndexRequest = serde_json::from_value(payload)
        .map_err(|e| crate::error::ApiError::bad_request(format!("Invalid create index request: {}", e)))?;
    
    // Forward to orchestrator
    let orchestrator_url = format!("{}/indices/{}", state.config.orchestrator_url, index);
    
    let response = state.orchestrator_client
        .post(&orchestrator_url)
        .json(&create_request)
        .send()
        .await
        .map_err(|e| crate::error::ApiError::service_unavailable(format!("Orchestrator error: {}", e)))?;
    
    if !response.status().is_success() {
        return Err(crate::error::ApiError::service_unavailable(
            format!("Orchestrator returned status: {}", response.status())
        ));
    }
    
    let result: Value = response.json().await
        .map_err(|e| crate::error::ApiError::internal_error(format!("Failed to parse response: {}", e)))?;
    
    info!(index = %index, "Index created successfully");
    
    Ok(Json(result))
}

/// Update an existing Elasticsearch index
/// 
/// Updates the settings or mappings of an existing index.
/// Note that some settings cannot be changed after index creation.
#[utoipa::path(
    put,
    path = "/{index}",
    params(
        ("index" = String, Path, description = "Elasticsearch index name")
    ),
    request_body = Value,
    responses(
        (status = 200, description = "Index updated successfully"),
        (status = 400, description = "Invalid index configuration"),
        (status = 404, description = "Index not found"),
        (status = 500, description = "Index update error")
    ),
    tag = "Index Management"
)]
#[instrument(skip(state))]
pub async fn update_index(
    State(state): State<AppState>,
    Path(index): Path<String>,
    Json(payload): Json<Value>,
) -> Result<Json<Value>> {
    info!(index = %index, "Updating index");
    
    // Forward to orchestrator
    let orchestrator_url = format!("{}/indices/{}", state.config.orchestrator_url, index);
    
    let response = state.orchestrator_client
        .put(&orchestrator_url)
        .json(&payload)
        .send()
        .await
        .map_err(|e| crate::error::ApiError::service_unavailable(format!("Orchestrator error: {}", e)))?;
    
    if !response.status().is_success() {
        return Err(crate::error::ApiError::service_unavailable(
            format!("Orchestrator returned status: {}", response.status())
        ));
    }
    
    let result: Value = response.json().await
        .map_err(|e| crate::error::ApiError::internal_error(format!("Failed to parse response: {}", e)))?;
    
    info!(index = %index, "Index updated successfully");
    
    Ok(Json(result))
}

/// Delete an Elasticsearch index
/// 
/// Permanently deletes an index and all its data.
/// This operation cannot be undone.
#[utoipa::path(
    delete,
    path = "/{index}",
    params(
        ("index" = String, Path, description = "Elasticsearch index name")
    ),
    responses(
        (status = 200, description = "Index deleted successfully"),
        (status = 404, description = "Index not found"),
        (status = 500, description = "Index deletion error")
    ),
    tag = "Index Management"
)]
#[instrument(skip(state))]
pub async fn delete_index(
    State(state): State<AppState>,
    Path(index): Path<String>,
) -> Result<Json<Value>> {
    info!(index = %index, "Deleting index");
    
    // Forward to orchestrator
    let orchestrator_url = format!("{}/indices/{}", state.config.orchestrator_url, index);
    
    let response = state.orchestrator_client
        .delete(&orchestrator_url)
        .send()
        .await
        .map_err(|e| crate::error::ApiError::service_unavailable(format!("Orchestrator error: {}", e)))?;
    
    if !response.status().is_success() {
        return Err(crate::error::ApiError::service_unavailable(
            format!("Orchestrator returned status: {}", response.status())
        ));
    }
    
    let result: Value = response.json().await
        .map_err(|e| crate::error::ApiError::internal_error(format!("Failed to parse response: {}", e)))?;
    
    info!(index = %index, "Index deleted successfully");
    
    Ok(Json(result))
}

/// Get information about a specific Elasticsearch index
/// 
/// Retrieves detailed information about an index including its settings, mappings, and statistics.
#[utoipa::path(
    get,
    path = "/{index}",
    params(
        ("index" = String, Path, description = "Elasticsearch index name")
    ),
    responses(
        (status = 200, description = "Index information", body = Value),
        (status = 404, description = "Index not found"),
        (status = 500, description = "Error retrieving index info")
    ),
    tag = "Index Management"
)]
#[instrument(skip(state))]
pub async fn get_index(
    State(state): State<AppState>,
    Path(index): Path<String>,
) -> Result<Json<Value>> {
    info!(index = %index, "Getting index info");
    
    // Forward to orchestrator
    let orchestrator_url = format!("{}/indices/{}", state.config.orchestrator_url, index);
    
    let response = state.orchestrator_client
        .get(&orchestrator_url)
        .send()
        .await
        .map_err(|e| crate::error::ApiError::service_unavailable(format!("Orchestrator error: {}", e)))?;
    
    if !response.status().is_success() {
        return Err(crate::error::ApiError::service_unavailable(
            format!("Orchestrator returned status: {}", response.status())
        ));
    }
    
    let result: Value = response.json().await
        .map_err(|e| crate::error::ApiError::internal_error(format!("Failed to parse response: {}", e)))?;
    
    Ok(Json(result))
}

/// List all Elasticsearch indices
/// 
/// Retrieves a list of all indices in the cluster with their basic information.
#[utoipa::path(
    get,
    path = "/",
    responses(
        (status = 200, description = "List of indices", body = Vec<IndexInfo>),
        (status = 500, description = "Error retrieving indices")
    ),
    tag = "Index Management"
)]
#[instrument(skip(state))]
pub async fn list_indices(
    State(state): State<AppState>,
) -> Result<Json<Vec<IndexInfo>>> {
    info!("Listing indices");
    
    // Forward to orchestrator
    let orchestrator_url = format!("{}/indices", state.config.orchestrator_url);
    
    let response = state.orchestrator_client
        .get(&orchestrator_url)
        .send()
        .await
        .map_err(|e| crate::error::ApiError::service_unavailable(format!("Orchestrator error: {}", e)))?;
    
    if !response.status().is_success() {
        return Err(crate::error::ApiError::service_unavailable(
            format!("Orchestrator returned status: {}", response.status())
        ));
    }
    
    let result: Vec<IndexInfo> = response.json().await
        .map_err(|e| crate::error::ApiError::internal_error(format!("Failed to parse response: {}", e)))?;
    
    info!(count = result.len(), "Retrieved {} indices", result.len());
    
    Ok(Json(result))
}
