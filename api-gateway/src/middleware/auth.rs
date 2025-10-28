use axum::{
    extract::Request,
    http::{HeaderMap, HeaderValue},
    response::Response,
};
use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
use tower::Layer;
use tracing::info;

use crate::config::Config;
use crate::models::{AuthContext, JwtClaims};
use crate::error::ApiError;

#[derive(Clone)]
pub struct AuthLayer {
    config: Config,
}

impl AuthLayer {
    pub fn new(config: Config) -> Self {
        Self { config }
    }
}

impl<S> Layer<S> for AuthLayer {
    type Service = AuthMiddleware<S>;

    fn layer(&self, inner: S) -> Self::Service {
        AuthMiddleware {
            inner,
            config: self.config.clone(),
        }
    }
}

#[derive(Clone)]
pub struct AuthMiddleware<S> {
    inner: S,
    config: Config,
}

impl<S> tower::Service<Request> for AuthMiddleware<S>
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

    fn call(&mut self, mut request: Request) -> Self::Future {
        let config = self.config.clone();
        let future = self.inner.call(request);

        Box::pin(async move {
            // Extract auth context from headers
            let auth_context = extract_auth_context(&config, request.headers()).await?;
            
            // Insert auth context into request extensions
            request.extensions_mut().insert(auth_context);
            
            // Call the next middleware/handler
            future.await
        })
    }
}

async fn extract_auth_context(
    config: &Config,
    headers: &HeaderMap,
) -> Result<AuthContext, ApiError> {
    // Try API key authentication first
    if let Some(api_key) = headers.get(&config.api_key_header) {
        return authenticate_with_api_key(config, api_key).await;
    }
    
    // Try JWT authentication
    if let Some(auth_header) = headers.get("Authorization") {
        if let Ok(auth_str) = auth_header.to_str() {
            if auth_str.starts_with("Bearer ") {
                let token = &auth_str[7..];
                return authenticate_with_jwt(config, token).await;
            }
        }
    }
    
    // No authentication provided
    Err(ApiError::AuthenticationFailed(
        "No authentication provided. Use API key or JWT token.".to_string()
    ))
}

async fn authenticate_with_api_key(
    _config: &Config,
    api_key: &HeaderValue,
) -> Result<AuthContext, ApiError> {
    let api_key_str = api_key.to_str()
        .map_err(|_| ApiError::AuthenticationFailed("Invalid API key format".to_string()))?;
    
    // In a real implementation, you would validate the API key against a database
    // For now, we'll do a simple validation
    if api_key_str.len() < 32 {
        return Err(ApiError::AuthenticationFailed("Invalid API key".to_string()));
    }
    
    // Extract tenant ID from API key (in real implementation, this would be looked up)
    let tenant_id = extract_tenant_from_api_key(api_key_str)?;
    
    info!(tenant_id = %tenant_id, "Authenticated with API key");
    
    Ok(AuthContext {
        tenant_id,
        user_id: None,
        permissions: vec!["read".to_string(), "write".to_string()],
        api_key: Some(api_key_str.to_string()),
    })
}

async fn authenticate_with_jwt(
    config: &Config,
    token: &str,
) -> Result<AuthContext, ApiError> {
    let decoding_key = DecodingKey::from_secret(config.jwt_secret.as_ref());
    let validation = Validation::new(Algorithm::HS256);
    
    let token_data = decode::<JwtClaims>(token, &decoding_key, &validation)
        .map_err(|e| ApiError::AuthenticationFailed(format!("Invalid JWT token: {}", e)))?;
    
    let claims = token_data.claims;
    
    // Check if token is expired
    let now = chrono::Utc::now().timestamp() as u64;
    if claims.exp < now {
        return Err(ApiError::AuthenticationFailed("JWT token expired".to_string()));
    }
    
    info!(
        tenant_id = %claims.tenant_id,
        user_id = %claims.sub,
        "Authenticated with JWT token"
    );
    
    Ok(AuthContext {
        tenant_id: claims.tenant_id,
        user_id: Some(claims.sub),
        permissions: claims.permissions,
        api_key: None,
    })
}

fn extract_tenant_from_api_key(api_key: &str) -> Result<String, ApiError> {
    // In a real implementation, you would:
    // 1. Decode/hash the API key
    // 2. Look up the tenant ID in a database
    // 3. Return the associated tenant ID
    
    // For now, we'll use a simple prefix-based approach
    if api_key.starts_with("tenant_") {
        let parts: Vec<&str> = api_key.split('_').collect();
        if parts.len() >= 2 {
            return Ok(parts[1].to_string());
        }
    }
    
    Err(ApiError::AuthenticationFailed("Invalid API key format".to_string()))
}

// Helper function to extract auth context from request extensions
pub fn get_auth_context(request: &Request) -> Option<&AuthContext> {
    request.extensions().get::<AuthContext>()
}
