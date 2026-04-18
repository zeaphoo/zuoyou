// API v1 routes
use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;

use crate::api_server::server::ApiState;

/// Create v1 API router
pub fn router() -> Router<Arc<ApiState>> {
    Router::new()
        .route("/ping", get(crate::api_server::server::ping))
        .route("/status", get(crate::api_server::server::get_status))
        .route("/start", post(crate::api_server::server::start_bot))
        .route("/stop", post(crate::api_server::server::stop_bot))
        .route("/strategies", get(crate::api_server::server::list_strategies))
        .route("/trades", get(crate::api_server::server::get_trades))
        .route("/profit", get(crate::api_server::server::get_profit))
        .route("/balance", get(crate::api_server::server::get_balance))
        .route("/pairs", get(crate::api_server::server::get_pairs))
        .route("/timeframes", get(crate::api_server::server::get_timeframes))
}
