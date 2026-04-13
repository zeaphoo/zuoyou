use axum::{
    routing::{get, post},
    Router,
    Json,
    extract::State,
    response::IntoResponse,
};
use std::sync::Arc;
use serde::Deserialize;

use crate::api_server::server::ApiState;

/// Backtest routes
pub fn router() -> Router<Arc<ApiState>> {
    Router::new()
        .route("/backtest", post(run_backtest))
        .route("/backtest", get(get_backtest_result))
        .route("/backtest/abort", get(abort_backtest))
        .route("/backtest/status", get(get_backtest_status))
}

/// Run backtest
async fn run_backtest(
    State(_state): State<Arc<ApiState>>,
    Json(_payload): Json<BacktestPayload>
) -> impl IntoResponse {
    // TODO: Execute backtest
    Json(serde_json::json!({
        "status": "running",
        "backtest_id": "bt_001",
        "message": "Backtest started"
    }))
}

/// Get backtest result
async fn get_backtest_result(State(_state): State<Arc<ApiState>>) -> impl IntoResponse {
    // TODO: Return completed backtest results
    Json(serde_json::json!({
        "status": "completed",
        "strategy": "SampleStrategy",
        "results": {
            "total_trades": 0,
            "profit_total": 0.0,
            "win_rate": 0.0
        }
    }))
}

/// Abort backtest
async fn abort_backtest() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "aborted",
        "message": "Backtest aborted"
    }))
}

/// Get backtest status
async fn get_backtest_status() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "idle",
        "running": false,
        "progress": 0.0
    }))
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct BacktestPayload {
    strategy: String,
    timeframe: Option<String>,
    timerange: Option<String>,
    max_open_trades: Option<i32>,
    stake_amount: Option<String>,
    position_stacking: Option<bool>,
    enable_protections: Option<bool>,
}
