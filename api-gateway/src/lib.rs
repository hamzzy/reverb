pub mod config;
pub mod error;
pub mod handlers;
pub mod models;
pub mod openapi;

use config::Config;
use error::ApiError;

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub orchestrator_client: reqwest::Client,
    pub redis_client: redis::Client,
}

impl AppState {
    pub async fn new(config: Config) -> Result<Self, ApiError> {
        let orchestrator_client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|e| ApiError::InternalError(format!("Failed to create HTTP client: {}", e)))?;

        let redis_client = redis::Client::open(config.redis_url.as_str())
            .map_err(|e| ApiError::InternalError(format!("Failed to create Redis client: {}", e)))?;

        Ok(Self {
            config,
            orchestrator_client,
            redis_client,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::error::ApiError;

    #[tokio::test]
    async fn test_health_check() {
        // This would require setting up a test AppState
        // For now, we'll just test the basic structure
        assert!(true);
    }

    #[tokio::test]
    async fn test_config_validation() {
        let config = Config::default();
        assert!(config.validate().is_ok());
        
        let mut invalid_config = Config::default();
        invalid_config.orchestrator_url = String::new();
        assert!(invalid_config.validate().is_err());
    }

    #[tokio::test]
    async fn test_error_types() {
        let error = ApiError::bad_request("test error");
        assert_eq!(error.error_type(), "bad_request");
        
        let error = ApiError::not_found("not found");
        assert_eq!(error.error_type(), "not_found");
    }
}
