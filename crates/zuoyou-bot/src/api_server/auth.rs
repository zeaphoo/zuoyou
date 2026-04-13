// API authentication middleware
use axum::{
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
};

/// Authentication middleware
pub async fn auth_middleware(
    request: Request<axum::body::Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    // TODO: Implement JWT or API key authentication
    // For now, allow all requests
    Ok(next.run(request).await)
}
