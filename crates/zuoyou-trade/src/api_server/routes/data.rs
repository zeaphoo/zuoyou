use axum::{
    routing::get,
    Router,
    Json,
    extract::{State, Query},
    response::IntoResponse,
};
use std::sync::Arc;
use serde::Deserialize;

use crate::api_server::server::ApiState;

/// Data routes
pub fn router() -> Router<Arc<ApiState>> {
    Router::new()
        .route("/pair_candles", get(get_pair_candles))
        .route("/pair_history", get(get_pair_history))
        .route("/plot_config", get(get_plot_config))
}

/// Get pair candle data
async fn get_pair_candles(
    State(state): State<Arc<ApiState>>,
    Query(params): Query<CandleQuery>
) -> impl IntoResponse {
    // TODO: Fetch from data provider
    Json(serde_json::json!({
        "pair": params.pair,
        "timeframe": params.timeframe.unwrap_or_else(|| state.config.timeframe.clone()),
        "columns": ["date", "open", "high", "low", "close", "volume"],
        "data": [],
        "length": 0
    }))
}

/// Get pair historical data
async fn get_pair_history(
    State(state): State<Arc<ApiState>>,
    Query(params): Query<HistoryQuery>
) -> impl IntoResponse {
    // TODO: Fetch from data provider
    Json(serde_json::json!({
        "pair": params.pair,
        "timeframe": params.timeframe.unwrap_or_else(|| state.config.timeframe.clone()),
        "timerange": params.timerange,
        "columns": ["date", "open", "high", "low", "close", "volume"],
        "data": [],
        "length": 0
    }))
}

/// Get plot configuration
async fn get_plot_config(State(_state): State<Arc<ApiState>>) -> impl IntoResponse {
    Json(serde_json::json!({
        "main_plot": {},
        "subplots": {}
    }))
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct CandleQuery {
    pair: String,
    timeframe: Option<String>,
    limit: Option<usize>,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct HistoryQuery {
    pair: String,
    timeframe: Option<String>,
    timerange: Option<String>,
    strategy: Option<String>,
}
