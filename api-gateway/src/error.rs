use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ApiError {
    #[error("Authentication failed: {0}")]
    AuthenticationFailed(String),
    
    #[error("Authorization failed: {0}")]
    AuthorizationFailed(String),
    
    #[error("Rate limit exceeded: {0}")]
    RateLimitExceeded(String),
    
    #[error("Bad request: {0}")]
    BadRequest(String),
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("Internal server error: {0}")]
    InternalError(String),
    
    #[error("Service unavailable: {0}")]
    ServiceUnavailable(String),
    
    #[error("Timeout: {0}")]
    Timeout(String),
    
    #[error("Validation error: {0}")]
    ValidationError(String),
    
    #[error("Configuration error: {0}")]
    ConfigError(String),
    
    #[error("Redis error: {0}")]
    RedisError(#[from] redis::RedisError),
    
    #[error("HTTP client error: {0}")]
    HttpClientError(#[from] reqwest::Error),
    
    #[error("JSON serialization error: {0}")]
    JsonError(#[from] serde_json::Error),
    
    #[error("JWT error: {0}")]
    JwtError(#[from] jsonwebtoken::errors::Error),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            ApiError::AuthenticationFailed(ref msg) => (StatusCode::UNAUTHORIZED, msg.clone()),
            ApiError::AuthorizationFailed(ref msg) => (StatusCode::FORBIDDEN, msg.clone()),
            ApiError::RateLimitExceeded(ref msg) => (StatusCode::TOO_MANY_REQUESTS, msg.clone()),
            ApiError::BadRequest(ref msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            ApiError::NotFound(ref msg) => (StatusCode::NOT_FOUND, msg.clone()),
            ApiError::ValidationError(ref msg) => (StatusCode::UNPROCESSABLE_ENTITY, msg.clone()),
            ApiError::Timeout(ref msg) => (StatusCode::REQUEST_TIMEOUT, msg.clone()),
            ApiError::ServiceUnavailable(ref msg) => (StatusCode::SERVICE_UNAVAILABLE, msg.clone()),
            ApiError::InternalError(ref msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg.clone()),
            ApiError::ConfigError(ref msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg.clone()),
            ApiError::RedisError(ref err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
            ApiError::HttpClientError(ref err) => (StatusCode::BAD_GATEWAY, err.to_string()),
            ApiError::JsonError(ref err) => (StatusCode::BAD_REQUEST, err.to_string()),
            ApiError::JwtError(ref err) => (StatusCode::UNAUTHORIZED, err.to_string()),
        };

        let body = Json(json!({
            "error": {
                "type": self.error_type(),
                "message": error_message,
                "timestamp": chrono::Utc::now().to_rfc3339(),
            }
        }));

        (status, body).into_response()
    }
}

impl ApiError {
    pub fn error_type(&self) -> &'static str {
        match self {
            ApiError::AuthenticationFailed(_) => "authentication_failed",
            ApiError::AuthorizationFailed(_) => "authorization_failed",
            ApiError::RateLimitExceeded(_) => "rate_limit_exceeded",
            ApiError::BadRequest(_) => "bad_request",
            ApiError::NotFound(_) => "not_found",
            ApiError::ValidationError(_) => "validation_error",
            ApiError::Timeout(_) => "timeout",
            ApiError::ServiceUnavailable(_) => "service_unavailable",
            ApiError::InternalError(_) => "internal_error",
            ApiError::ConfigError(_) => "config_error",
            ApiError::RedisError(_) => "redis_error",
            ApiError::HttpClientError(_) => "http_client_error",
            ApiError::JsonError(_) => "json_error",
            ApiError::JwtError(_) => "jwt_error",
        }
    }
}

// Helper function to create common errors
impl ApiError {
    pub fn bad_request(msg: impl Into<String>) -> Self {
        Self::BadRequest(msg.into())
    }
    
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound(msg.into())
    }
    
    pub fn internal_error(msg: impl Into<String>) -> Self {
        Self::InternalError(msg.into())
    }
    
    pub fn service_unavailable(msg: impl Into<String>) -> Self {
        Self::ServiceUnavailable(msg.into())
    }
    
    pub fn timeout(msg: impl Into<String>) -> Self {
        Self::Timeout(msg.into())
    }
    
    pub fn validation_error(msg: impl Into<String>) -> Self {
        Self::ValidationError(msg.into())
    }
}

// Result type alias for convenience
pub type Result<T> = std::result::Result<T, ApiError>;