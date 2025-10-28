use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Authentication failed: {0}")]
    Authentication(String),
    
    #[error("Rate limit exceeded")]
    RateLimitExceeded,
    
    #[error("Internal server error: {0}")]
    Internal(#[from] anyhow::Error),
    
    #[error("Configuration error: {0}")]
    Config(#[from] config::ConfigError),
    
    #[error("Redis error: {0}")]
    Redis(#[from] redis::RedisError),
    
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
}

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, error_message) = match self {
            AppError::Authentication(_) => (axum::http::StatusCode::UNAUTHORIZED, self.to_string()),
            AppError::RateLimitExceeded => (axum::http::StatusCode::TOO_MANY_REQUESTS, self.to_string()),
            AppError::Internal(_) => (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string()),
            AppError::Config(_) => (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Configuration error".to_string()),
            AppError::Redis(_) => (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Cache error".to_string()),
            AppError::Http(_) => (axum::http::StatusCode::BAD_GATEWAY, "Service unavailable".to_string()),
        };

        (status, error_message).into_response()
    }
}
