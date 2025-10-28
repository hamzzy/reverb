use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub llm_service_url: String,
    pub elasticsearch_url: String,
    pub redis_url: String,
    pub max_iterations: u8,
    pub quality_threshold: f32,
}

impl Config {
    pub fn from_env() -> Result<Self, config::ConfigError> {
        Ok(Config {
            llm_service_url: env::var("LLM_SERVICE_URL")
                .unwrap_or_else(|_| "http://localhost:8000".to_string()),
            elasticsearch_url: env::var("ELASTICSEARCH_URL")
                .unwrap_or_else(|_| "http://localhost:9201".to_string()),
            redis_url: env::var("REDIS_URL")
                .unwrap_or_else(|_| "redis://localhost:6379".to_string()),
            max_iterations: env::var("MAX_ITERATIONS")
                .unwrap_or_else(|_| "3".to_string())
                .parse()
                .unwrap_or(3),
            quality_threshold: env::var("QUALITY_THRESHOLD")
                .unwrap_or_else(|_| "0.8".to_string())
                .parse()
                .unwrap_or(0.8),
        })
    }
}
