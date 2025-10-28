use axum::{
    extract::Request,
    http::HeaderMap,
    response::Response,
};
use governor::{Quota, RateLimiter, DefaultDirectRateLimiter};
use std::num::NonZeroU32;
use std::sync::Arc;
use tower::Layer;
use tracing::{info, warn};

use crate::config::Config;
use crate::error::ApiError;

#[derive(Clone)]
pub struct RateLimitLayer {
    limiter: Arc<DefaultDirectRateLimiter>,
    config: Config,
}

impl RateLimitLayer {
    pub fn new(config: Config) -> Self {
        let quota = Quota::per_minute(NonZeroU32::new(config.rate_limit_requests_per_minute).unwrap());
        let limiter = Arc::new(RateLimiter::direct(quota));
        
        Self { limiter, config }
    }
}

impl<S> Layer<S> for RateLimitLayer {
    type Service = RateLimitMiddleware<S>;

    fn layer(&self, inner: S) -> Self::Service {
        RateLimitMiddleware {
            inner,
            limiter: self.limiter.clone(),
            config: self.config.clone(),
        }
    }
}

#[derive(Clone)]
pub struct RateLimitMiddleware<S> {
    inner: S,
    limiter: Arc<DefaultDirectRateLimiter>,
    config: Config,
}

impl<S> tower::Service<Request> for RateLimitMiddleware<S>
where
    S: tower::Service<Request, Response = Response> + Send + 'static,
    S::Future: Send + 'static,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = std::pin::Pin<Box<dyn std::future::Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut std::task::Context<'_>) -> std::task::Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, request: Request) -> Self::Future {
        let limiter = self.limiter.clone();
        let config = self.config.clone();
        let future = self.inner.call(request);

        Box::pin(async move {
            // Extract client identifier for rate limiting
            let client_id = extract_client_id(&config, request.headers());
            
            // Check rate limit
            match limiter.check() {
                Ok(_) => {
                    info!(client_id = %client_id, "Rate limit check passed");
                    future.await
                }
                Err(_) => {
                    warn!(client_id = %client_id, "Rate limit exceeded");
                    Err(ApiError::RateLimitExceeded(
                        format!("Rate limit exceeded for client: {}", client_id)
                    ).into())
                }
            }
        })
    }
}

fn extract_client_id(_config: &Config, headers: &HeaderMap) -> String {
    // Try to get client IP from X-Forwarded-For header first
    if let Some(forwarded_for) = headers.get("X-Forwarded-For") {
        if let Ok(ip_str) = forwarded_for.to_str() {
            // Take the first IP in the chain
            if let Some(first_ip) = ip_str.split(',').next() {
                return first_ip.trim().to_string();
            }
        }
    }
    
    // Try to get client IP from X-Real-IP header
    if let Some(real_ip) = headers.get("X-Real-IP") {
        if let Ok(ip_str) = real_ip.to_str() {
            return ip_str.to_string();
        }
    }
    
    // Try to get tenant ID from auth context for per-tenant rate limiting
    if let Some(auth_context) = headers.get("X-Auth-Context") {
        if let Ok(context_str) = auth_context.to_str() {
            // Parse tenant ID from auth context
            if let Some(tenant_id) = extract_tenant_from_context(context_str) {
                return format!("tenant:{}", tenant_id);
            }
        }
    }
    
    // Fallback to a default identifier
    "default".to_string()
}

fn extract_tenant_from_context(context_str: &str) -> Option<String> {
    // Simple parsing - in a real implementation, you'd use proper JSON parsing
    if let Some(start) = context_str.find("tenant_id\":\"") {
        let start = start + 12; // Length of "tenant_id":""
        if let Some(end) = context_str[start..].find('"') {
            return Some(context_str[start..start + end].to_string());
        }
    }
    None
}

// Per-tenant rate limiter (for more sophisticated rate limiting)
pub struct TenantRateLimiter {
    limiters: std::collections::HashMap<String, Arc<DefaultDirectRateLimiter>>,
    config: Config,
}

impl TenantRateLimiter {
    pub fn new(config: Config) -> Self {
        Self {
            limiters: std::collections::HashMap::new(),
            config,
        }
    }
    
    pub fn check_tenant_limit(&mut self, tenant_id: &str) -> Result<(), ApiError> {
        let limiter = self.limiters.entry(tenant_id.to_string())
            .or_insert_with(|| {
                let quota = Quota::per_minute(
                    NonZeroU32::new(self.config.rate_limit_requests_per_minute).unwrap()
                );
                Arc::new(RateLimiter::direct(quota))
            });
        
        limiter.check()
            .map_err(|_| ApiError::RateLimitExceeded(
                format!("Rate limit exceeded for tenant: {}", tenant_id)
            ))
    }
}
