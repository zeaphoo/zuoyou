use axum::{
    routing::{get, post, delete},
    Router,
    Json,
    extract::{State, Path, Query},
    response::IntoResponse,
};
use std::sync::Arc;
use serde::Deserialize;

use crate::api_server::server::ApiState;

/// Trading routes
pub fn router() -> Router<Arc<ApiState>> {
    Router::new()
        .route("/count", get(get_count))
        .route("/entries", get(get_entries))
        .route("/exits", get(get_exits))
        .route("/performance", get(get_performance))
        .route("/profit", get(get_profit))
        .route("/status", get(get_status))
        .route("/trade/{trade_id}", get(get_trade))
        .route("/trades", get(get_trades))
        .route("/daily", get(get_daily))
        .route("/weekly", get(get_weekly))
        .route("/monthly", get(get_monthly))
        .route("/forceenter", post(force_enter))
        .route("/forceexit", post(force_exit))
        .route("/trade/{trade_id}/cancel", delete(cancel_trade_order))
}

/// Get trade count
async fn get_count(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    Json(serde_json::json!({
        "current": 0,
        "max": state.config.max_open_trades,
        "total_stake": 0
    }))
}

/// Get entry signals
async fn get_entries() -> impl IntoResponse {
    Json(serde_json::json!({
        "entries": []
    }))
}

/// Get exit signals
async fn get_exits() -> impl IntoResponse {
    Json(serde_json::json!({
        "exits": []
    }))
}

/// Get performance
async fn get_performance() -> impl IntoResponse {
    Json(serde_json::json!({
        "performance": []
    }))
}

/// Get profit
async fn get_profit() -> impl IntoResponse {
    Json(serde_json::json!({
        "profit_closed_coin": 0.0,
        "profit_closed_pct": 0.0,
        "profit_all_coin": 0.0,
        "profit_all_pct": 0.0,
        "trade_count": 0
    }))
}

/// Get trade status
async fn get_status() -> impl IntoResponse {
    Json(serde_json::json!({
        "trades": [],
        "trades_count": 0
    }))
}

/// Get single trade
async fn get_trade(Path(trade_id): Path<i64>) -> impl IntoResponse {
    Json(serde_json::json!({
        "trade_id": trade_id,
        "pair": "",
        "is_open": true
    }))
}

/// Get all trades
async fn get_trades(Query(params): Query<TradeQuery>) -> impl IntoResponse {
    Json(serde_json::json!({
        "trades": [],
        "trades_count": 0,
        "offset": params.offset.unwrap_or(0),
        "limit": params.limit.unwrap_or(50)
    }))
}

/// Trade query parameters
#[derive(Deserialize)]
struct TradeQuery {
    offset: Option<usize>,
    limit: Option<usize>,
}

/// Get daily profit
async fn get_daily(Query(_params): Query<TimeQuery>) -> impl IntoResponse {
    Json(serde_json::json!({
        "data": [],
        "fiat_display_currency": "USD"
    }))
}

/// Get weekly profit
async fn get_weekly() -> impl IntoResponse {
    Json(serde_json::json!({
        "data": [],
        "fiat_display_currency": "USD"
    }))
}

/// Get monthly profit
async fn get_monthly() -> impl IntoResponse {
    Json(serde_json::json!({
        "data": [],
        "fiat_display_currency": "USD"
    }))
}

/// Time query parameters
#[derive(Deserialize)]
#[allow(dead_code)]
struct TimeQuery {
    timescale: Option<usize>,
}

/// Force enter position
async fn force_enter(Json(payload): Json<ForceEnterPayload>) -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "pending",
        "message": format!("Force entering {}", payload.pair),
        "trade_id": 0
    }))
}

/// Force enter payload
#[derive(Deserialize)]
#[allow(dead_code)]
struct ForceEnterPayload {
    pair: String,
    #[serde(default)]
    side: String,
    #[serde(default)]
    ordertype: String,
    #[serde(default)]
    stakeamount: Option<String>,
    #[serde(default)]
    enter_tag: Option<String>,
}

/// Force exit position
async fn force_exit(Json(payload): Json<ForceExitPayload>) -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "pending",
        "message": format!("Force exiting trade {}", payload.tradeid),
        "trade_id": payload.tradeid
    }))
}

/// Force exit payload
#[derive(Deserialize)]
#[allow(dead_code)]
struct ForceExitPayload {
    tradeid: i64,
    #[serde(default)]
    ordertype: String,
    #[serde(default)]
    amount: Option<String>,
}

/// Cancel trade order
async fn cancel_trade_order(Path(trade_id): Path<i64>) -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "cancelled",
        "message": format!("Order for trade {} cancelled", trade_id),
        "trade_id": trade_id
    }))
}
