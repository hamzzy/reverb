use axum::{
    extract::Request,
    http::{HeaderMap, Method, Uri},
    response::Response,
};
use std::time::Instant;
use tower::Layer;
use tracing::{info, warn, error};
use uuid::Uuid;

use crate::config::Config;

#[derive(Clone)]
pub struct LoggingLayer {
    config: Config,
}

impl LoggingLayer {
    pub fn new(config: Config) -> Self {
        Self { config }
    }
}

impl<S> Layer<S> for LoggingLayer {
    type Service = LoggingMiddleware<S>;

    fn layer(&self, inner: S) -> Self::Service {
        LoggingMiddleware {
            inner,
            config: self.config.clone(),
        }
    }
}

#[derive(Clone)]
pub struct LoggingMiddleware<S> {
    inner: S,
    config: Config,
}

impl<S> tower::Service<Request> for LoggingMiddleware<S>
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
        let config = self.config.clone();
        let start_time = Instant::now();
        let request_id = Uuid::new_v4().to_string();
        let trace_id = Uuid::new_v4().to_string();
        
        // Extract request information
        let method = request.method().clone();
        let uri = request.uri().clone();
        let headers = request.headers().clone();
        
        // Log request start
        log_request_start(&method, &uri, &headers, &request_id, &trace_id);
        
        let future = self.inner.call(request);

        Box::pin(async move {
            match future.await {
                Ok(response) => {
                    let duration = start_time.elapsed();
                    log_request_success(&method, &uri, response.status().as_u16(), duration, &request_id, &trace_id);
                    Ok(response)
                }
                Err(error) => {
                    let duration = start_time.elapsed();
                    log_request_error(&method, &uri, &format!("{:?}", error), duration, &request_id, &trace_id);
                    Err(error)
                }
            }
        })
    }
}

fn log_request_start(
    method: &Method,
    uri: &Uri,
    headers: &HeaderMap,
    request_id: &str,
    trace_id: &str,
) {
    let user_agent = headers
        .get("User-Agent")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("unknown");
    
    let content_length = headers
        .get("Content-Length")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("0");
    
    info!(
        request_id = %request_id,
        trace_id = %trace_id,
        method = %method,
        uri = %uri,
        user_agent = %user_agent,
        content_length = %content_length,
        "Request started"
    );
}

fn log_request_success(
    method: &Method,
    uri: &Uri,
    status_code: u16,
    duration: std::time::Duration,
    request_id: &str,
    trace_id: &str,
) {
    let duration_ms = duration.as_millis();
    
    info!(
        request_id = %request_id,
        trace_id = %trace_id,
        method = %method,
        uri = %uri,
        status_code = status_code,
        duration_ms = duration_ms,
        "Request completed successfully"
    );
}

fn log_request_error(
    method: &Method,
    uri: &Uri,
    error: &dyn std::fmt::Display,
    duration: std::time::Duration,
    request_id: &str,
    trace_id: &str,
) {
    let duration_ms = duration.as_millis();
    
    error!(
        request_id = %request_id,
        trace_id = %trace_id,
        method = %method,
        uri = %uri,
        error = %error,
        duration_ms = duration_ms,
        "Request failed"
    );
}

// Structured logging for search requests
pub fn log_search_request(
    index: &str,
    query_size: usize,
    tenant_id: &str,
    request_id: &str,
    trace_id: &str,
) {
    info!(
        request_id = %request_id,
        trace_id = %trace_id,
        index = %index,
        query_size = query_size,
        tenant_id = %tenant_id,
        "Search request received"
    );
}

pub fn log_search_response(
    index: &str,
    hits: u32,
    took_ms: u32,
    tenant_id: &str,
    request_id: &str,
    trace_id: &str,
) {
    info!(
        request_id = %request_id,
        trace_id = %trace_id,
        index = %index,
        hits = hits,
        took_ms = took_ms,
        tenant_id = %tenant_id,
        "Search response sent"
    );
}

// Error logging helpers
pub fn log_auth_error(
    error: &str,
    client_id: &str,
    request_id: &str,
    trace_id: &str,
) {
    warn!(
        request_id = %request_id,
        trace_id = %trace_id,
        client_id = %client_id,
        error = %error,
        "Authentication failed"
    );
}

pub fn log_rate_limit_exceeded(
    client_id: &str,
    request_id: &str,
    trace_id: &str,
) {
    warn!(
        request_id = %request_id,
        trace_id = %trace_id,
        client_id = %client_id,
        "Rate limit exceeded"
    );
}
