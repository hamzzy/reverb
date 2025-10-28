use utoipa::OpenApi;

use crate::models::*;

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::handlers::health::health_check,
        crate::handlers::health::metrics,
        crate::handlers::msearch::handle_msearch,
        crate::handlers::index_management::create_index,
        crate::handlers::index_management::update_index,
        crate::handlers::index_management::delete_index,
        crate::handlers::index_management::get_index,
        crate::handlers::index_management::list_indices,
    ),
    components(
        schemas(
            // Health models
            HealthResponse,
            ServiceHealth,
            
            // Search models
            SearchRequest,
            SearchResponse,
            Hits,
            Total,
            Hit,
            Shards,
            MultiSearchRequest,
            MultiSearchResponse,
            
            // Bulk models
            BulkRequest,
            BulkAction,
            BulkActionType,
            BulkResponse,
            BulkItem,
            BulkItemResult,
            BulkError,
            
            // Index models
            CreateIndexRequest,
            IndexInfo,
            
            // Auth models
            AuthContext,
            JwtClaims,
        )
    ),
    tags(
        (name = "Health", description = "Health check and monitoring endpoints"),
        (name = "Search", description = "Elasticsearch search operations"),
        (name = "Bulk Operations", description = "Bulk document operations"),
        (name = "Index Management", description = "Elasticsearch index management"),
    ),
    info(
        title = "API Gateway",
        description = "Production-grade API Gateway for Agentic Search System",
        version = "0.1.0",
        contact(
            name = "Ibrahim Hamzat",
            email = "hamat.ibrahim3@gmail.com"
        ),
        license(
            name = "MIT"
        )
    ),
    servers(
        (url = "http://localhost:8080", description = "Development server"),
        (url = "https://api.example.com", description = "Production server")
    )
)]
pub struct ApiDoc;
