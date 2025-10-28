use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    // Server configuration
    pub bind_address: String,
    pub debug_mode: bool,
    
    // Service URLs
    pub orchestrator_url: String,
    pub redis_url: String,
    
    // Authentication
    pub jwt_secret: String,
    pub api_key_header: String,
    
    // Rate limiting
    pub rate_limit_requests_per_minute: u32,
    pub rate_limit_burst_size: u32,
    
    // Logging
    pub log_level: String,
    pub log_format: String,
    
    // Metrics
    pub metrics_enabled: bool,
    pub metrics_port: u16,
    
    // Circuit breaker settings
    pub circuit_breaker_failure_threshold: u32,
    pub circuit_breaker_timeout: u64,
    pub circuit_breaker_recovery_timeout: u64,
}

impl Config {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        let config = Config {
            bind_address: env::var("BIND_ADDRESS")
                .unwrap_or_else(|_| "0.0.0.0:9200".to_string()),
            
            debug_mode: env::var("DEBUG_MODE")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .unwrap_or(false),
            
            orchestrator_url: env::var("ORCHESTRATOR_URL")
                .unwrap_or_else(|_| "http://orchestrator:8080".to_string()),
            
            redis_url: env::var("REDIS_URL")
                .unwrap_or_else(|_| "redis://redis:6379".to_string()),
            
            jwt_secret: env::var("JWT_SECRET")
                .unwrap_or_else(|_| "your-secret-key-change-in-production".to_string()),
            
            api_key_header: env::var("API_KEY_HEADER")
                .unwrap_or_else(|_| "X-API-Key".to_string()),
            
            rate_limit_requests_per_minute: env::var("RATE_LIMIT_RPM")
                .unwrap_or_else(|_| "1000".to_string())
                .parse()
                .unwrap_or(1000),
            
            rate_limit_burst_size: env::var("RATE_LIMIT_BURST")
                .unwrap_or_else(|_| "100".to_string())
                .parse()
                .unwrap_or(100),
            
            log_level: env::var("LOG_LEVEL")
                .unwrap_or_else(|_| "info".to_string()),
            
            log_format: env::var("LOG_FORMAT")
                .unwrap_or_else(|_| "json".to_string()),
            
            metrics_enabled: env::var("METRICS_ENABLED")
                .unwrap_or_else(|_| "true".to_string())
                .parse()
                .unwrap_or(true),
            
            metrics_port: env::var("METRICS_PORT")
                .unwrap_or_else(|_| "9090".to_string())
                .parse()
                .unwrap_or(9090),
            
            circuit_breaker_failure_threshold: env::var("CIRCUIT_BREAKER_FAILURE_THRESHOLD")
                .unwrap_or_else(|_| "5".to_string())
                .parse()
                .unwrap_or(5),
            
            circuit_breaker_timeout: env::var("CIRCUIT_BREAKER_TIMEOUT")
                .unwrap_or_else(|_| "30".to_string())
                .parse()
                .unwrap_or(30),
            
            circuit_breaker_recovery_timeout: env::var("CIRCUIT_BREAKER_RECOVERY_TIMEOUT")
                .unwrap_or_else(|_| "60".to_string())
                .parse()
                .unwrap_or(60),
        };
        
        Ok(config)
    }
    
    pub fn validate(&self) -> Result<(), String> {
        if self.orchestrator_url.is_empty() {
            return Err("ORCHESTRATOR_URL cannot be empty".to_string());
        }
        
        if self.redis_url.is_empty() {
            return Err("REDIS_URL cannot be empty".to_string());
        }
        
        if self.jwt_secret.len() < 32 {
            return Err("JWT_SECRET must be at least 32 characters long".to_string());
        }
        
        if self.rate_limit_requests_per_minute == 0 {
            return Err("RATE_LIMIT_RPM must be greater than 0".to_string());
        }
        
        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            bind_address: "0.0.0.0:9200".to_string(),
            debug_mode: false,
            orchestrator_url: "http://orchestrator:8080".to_string(),
            redis_url: "redis://redis:6379".to_string(),
            jwt_secret: "your-secret-key-change-in-production".to_string(),
            api_key_header: "X-API-Key".to_string(),
            rate_limit_requests_per_minute: 1000,
            rate_limit_burst_size: 100,
            log_level: "info".to_string(),
            log_format: "json".to_string(),
            metrics_enabled: true,
            metrics_port: 9090,
            circuit_breaker_failure_threshold: 5,
            circuit_breaker_timeout: 30,
            circuit_breaker_recovery_timeout: 60,
        }
    }
}