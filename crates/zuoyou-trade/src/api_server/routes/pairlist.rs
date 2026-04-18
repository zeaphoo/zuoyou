use axum::{
    routing::{get, post, delete},
    Router,
    Json,
    extract::State,
    response::IntoResponse,
};
use std::sync::Arc;
use serde::Deserialize;

use crate::api_server::server::ApiState;

/// Pairlist routes
pub fn router() -> Router<Arc<ApiState>> {
    Router::new()
        .route("/whitelist", get(get_whitelist))
        .route("/blacklist", get(get_blacklist))
        .route("/blacklist", post(add_to_blacklist))
        .route("/blacklist", delete(remove_from_blacklist))
        .route("/evaluate", post(evaluate_pairlist))
}

/// Get current whitelist
async fn get_whitelist(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    Json(serde_json::json!({
        "whitelist": state.config.whitelist,
        "length": state.config.whitelist.len()
    }))
}

/// Get current blacklist
async fn get_blacklist(State(_state): State<Arc<ApiState>>) -> impl IntoResponse {
    // TODO: Fetch from pairlist manager
    Json(serde_json::json!({
        "blacklist": [],
        "length": 0,
        "blacklist_expanded": []
    }))
}

/// Add pairs to blacklist
async fn add_to_blacklist(
    State(_state): State<Arc<ApiState>>,
    Json(payload): Json<BlacklistPayload>
) -> impl IntoResponse {
    // TODO: Update blacklist in pairlist manager
    Json(serde_json::json!({
        "status": "success",
        "message": format!("Added {} pairs to blacklist", payload.blacklist.len()),
        "blacklist": payload.blacklist
    }))
}

/// Remove pairs from blacklist
async fn remove_from_blacklist(
    State(_state): State<Arc<ApiState>>,
    Json(payload): Json<BlacklistPayload>
) -> impl IntoResponse {
    // TODO: Update blacklist in pairlist manager
    Json(serde_json::json!({
        "status": "success",
        "message": format!("Removed {} pairs from blacklist", payload.blacklist.len()),
        "blacklist": []
    }))
}

/// Evaluate pairlist
async fn evaluate_pairlist(
    State(state): State<Arc<ApiState>>,
    Json(_payload): Json<EvaluatePayload>
) -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "success",
        "whitelist": state.config.whitelist,
        "blacklist": [],
        "length": state.config.whitelist.len()
    }))
}

#[derive(Deserialize)]
struct BlacklistPayload {
    blacklist: Vec<String>,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct EvaluatePayload {
    pairlist: Option<Vec<String>>,
}
