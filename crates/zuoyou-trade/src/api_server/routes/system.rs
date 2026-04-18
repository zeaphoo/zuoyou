use axum::{
    routing::get,
    Router,
    Json,
    extract::State,
    response::IntoResponse,
};
use std::sync::Arc;

use crate::api_server::server::ApiState;

/// System routes
pub fn router() -> Router<Arc<ApiState>> {
    Router::new()
        .route("/logs", get(get_logs))
        .route("/version", get(get_version))
        .route("/health", get(get_health))
}

/// Get recent logs
async fn get_logs(State(_state): State<Arc<ApiState>>) -> impl IntoResponse {
    // TODO: Fetch from log buffer
    Json(serde_json::json!({
        "logs": [],
        "log_count": 0
    }))
}

/// Get version information
async fn get_version() -> impl IntoResponse {
    Json(serde_json::json!({
        "version": env!("CARGO_PKG_VERSION"),
        "api_version": "1.0",
        "framework": "Zuoyou"
    }))
}

/// Get health check
async fn get_health() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION")
    }))
}
