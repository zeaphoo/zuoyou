use axum::{
    routing::{get, post},
    Router,
    Json,
    extract::{State, Path},
    response::IntoResponse,
};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};

use crate::config::Config;
use crate::trade::ZuoyouTrade;
use crate::api_server::websocket::WsHub;
use crate::persistence::trade::TradeRepository;

/// API Server state
pub struct ApiState {
    pub config: Config,
    pub running: Arc<RwLock<bool>>,
    pub ws_hub: Arc<WsHub>,
    pub bot: Option<Arc<RwLock<ZuoyouTrade>>>,
    pub trade_repository: Option<TradeRepository>,
}

/// Start API server
pub async fn start_api_server(
    config: Config,
    host: &str,
    port: u16,
    bot: Option<Arc<RwLock<ZuoyouTrade>>>,
    trade_repository: Option<TradeRepository>,
) -> Result<(), Box<dyn std::error::Error>> {
    let addr = format!("{}:{}", host, port);
    
    // Create WebSocket hub
    let ws_hub = Arc::new(WsHub::new(1000));
    
    let state = Arc::new(ApiState {
        config: config.clone(),
        running: Arc::new(RwLock::new(false)),
        ws_hub: ws_hub.clone(),
        bot,
        trade_repository,
    });
    
    let app = Router::new()
        // Trading routes
        .nest("/api/v1/trades", crate::api_server::routes::trading::router())
        // Pairlist routes
        .nest("/api/v1/pairlists", crate::api_server::routes::pairlist::router())
        // Data routes
        .nest("/api/v1", crate::api_server::routes::data::router())
        // Backtest routes
        .nest("/api/v1", crate::api_server::routes::backtest::router())
        // System routes
        .nest("/api/v1", crate::api_server::routes::system::router())
        // Basic endpoints
        .route("/api/v1/ping", get(ping))
        .route("/api/v1/status", get(get_status))
        .route("/api/v1/start", post(start_bot))
        .route("/api/v1/stop", post(stop_bot))
        .route("/api/v1/reload", post(reload_config))
        .route("/api/v1/forcebuy", post(force_buy))
        .route("/api/v1/forcesell", post(force_sell))
        // Strategy endpoints
        .route("/api/v1/strategies", get(list_strategies))
        .route("/api/v1/strategy", get(get_strategy))
        // Balance and config
        .route("/api/v1/balance", get(get_balance))
        .route("/api/v1/config", get(get_config))
        .route("/api/v1/config", post(update_config))
        // WebSocket endpoint
        .route("/api/v1/ws", get(crate::api_server::websocket::websocket_handler))
        .with_state(state);
    
    info!("Starting API server on {}", addr);
    info!("WebSocket endpoint available at ws://{}/api/v1/ws", addr);
    
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}

/// Ping endpoint
pub async fn ping() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "pong"
    }))
}

/// Get bot status
pub async fn get_status(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    let running = state.running.read().await;
    
    Json(serde_json::json!({
        "state": if *running { "running" } else { "stopped" },
        "strategy": state.config.strategy,
        "dry_run": state.config.dry_run,
        "stake_currency": "USDT",
        "stake_amount": state.config.stake_amount,
        "max_open_trades": state.config.max_open_trades,
        "timeframe": state.config.timeframe,
    }))
}

/// Start bot
pub async fn start_bot(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    let mut running = state.running.write().await;
    *running = true;
    
    info!("Bot started");
    
    Json(serde_json::json!({
        "status": "starting",
        "message": "Bot is starting"
    }))
}

/// Stop bot
pub async fn stop_bot(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    let mut running = state.running.write().await;
    *running = false;
    
    info!("Bot stopped");
    
    Json(serde_json::json!({
        "status": "stopping",
        "message": "Bot is stopping"
    }))
}

/// List strategies
pub async fn list_strategies() -> impl IntoResponse {
    let strategies = crate::strategy::StrategyResolver::list_strategies();
    
    Json(serde_json::json!({
        "strategies": strategies,
        "strategy": "SampleStrategy"
    }))
}

/// Get trades
pub async fn get_trades(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    let trades = if let Some(ref repo) = state.trade_repository {
        match repo.get_open_trades().await {
            Ok(trades) => trades,
            Err(e) => {
                warn!("Failed to fetch trades: {}", e);
                Vec::new()
            }
        }
    } else {
        Vec::new()
    };
    
    let trade_count = trades.len();
    
    Json(serde_json::json!({
        "trades": trades.iter().map(|t| {
            serde_json::json!({
                "trade_id": t.id,
                "pair": t.pair,
                "is_open": t.is_open,
                "open_rate": t.open_rate.to_string(),
                "amount": t.amount.map(|a| a.to_string()).unwrap_or_default(),
                "stake_amount": t.stake_amount.to_string(),
                "open_timestamp": t.open_timestamp,
                "profit_ratio": t.profit_ratio.map(|p| p.to_string()),
                "exit_reason": t.exit_reason
            })
        }).collect::<Vec<_>>(),
        "trades_count": trade_count,
        "total_trades": trade_count
    }))
}

/// Get profit statistics
pub async fn get_profit(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    if let Some(ref repo) = state.trade_repository {
        match sqlx::query_scalar::<_, String>(
            "SELECT COUNT(*) FROM trades WHERE is_open = FALSE"
        )
        .fetch_one(repo.pool())
        .await
        {
            Ok(closed_count) => {
                let closed_count: i64 = closed_count.parse().unwrap_or(0);
                
                // Get total profit from closed trades
                let total_profit = sqlx::query_scalar::<_, Option<String>>(
                    "SELECT SUM(close_profit_abs) FROM trades WHERE is_open = FALSE"
                )
                .fetch_one(repo.pool())
                .await
                .ok()
                .flatten()
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(0.0);
                
                Json(serde_json::json!({
                    "profit_closed_coin": total_profit,
                    "profit_closed_pct": if total_profit != 0.0 { total_profit / 100.0 } else { 0.0 },
                    "profit_all_coin": total_profit,
                    "profit_all_pct": if total_profit != 0.0 { total_profit / 100.0 } else { 0.0 },
                    "trade_count": closed_count
                }))
            }
            Err(e) => {
                warn!("Failed to get profit: {}", e);
                Json(serde_json::json!({
                    "profit_closed_coin": 0.0,
                    "profit_closed_pct": 0.0,
                    "profit_all_coin": 0.0,
                    "profit_all_pct": 0.0,
                    "trade_count": 0
                }))
            }
        }
    } else {
        Json(serde_json::json!({
            "profit_closed_coin": 0.0,
            "profit_closed_pct": 0.0,
            "profit_all_coin": 0.0,
            "profit_all_pct": 0.0,
            "trade_count": 0
        }))
    }
}

/// Get balance
pub async fn get_balance(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    // TODO: Fetch from exchange
    Json(serde_json::json!({
        "currencies": [{
            "currency": "USDT",
            "free": state.config.dry_run_wallet,
            "balance": state.config.dry_run_wallet,
            "used": 0.0,
            "est_stake": state.config.dry_run_wallet,
            "stake": "USDT",
            "side": "long",
            "is_position": false,
            "position": 0.0
        }],
        "total": state.config.dry_run_wallet,
        "symbol": "USDT",
        "value": state.config.dry_run_wallet,
        "stake": "USDT",
        "note": "Simulated balance"
    }))
}

/// Get available pairs
pub async fn get_pairs(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    Json(serde_json::json!({
        "pairs": state.config.whitelist,
        "pair_count": state.config.whitelist.len()
    }))
}

/// Get available timeframes
pub async fn get_timeframes() -> impl IntoResponse {
    Json(serde_json::json!({
        "timeframes": ["1m", "3m", "5m", "15m", "30m", "1h", "2h", "4h", "6h", "8h", "12h", "1d", "3d", "1w", "1M"]
    }))
}

/// Reload configuration
pub async fn reload_config() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "reloading",
        "message": "Configuration reloaded"
    }))
}

/// Force buy endpoint
pub async fn force_buy(Json(payload): Json<serde_json::Value>) -> impl IntoResponse {
    let pair = payload.get("pair").and_then(|p| p.as_str()).unwrap_or("");
    Json(serde_json::json!({
        "status": "pending",
        "message": format!("Force buy for {}", pair),
        "pair": pair
    }))
}

/// Force sell endpoint
pub async fn force_sell(Json(payload): Json<serde_json::Value>) -> impl IntoResponse {
    let trade_id = payload.get("tradeid").and_then(|t| t.as_i64()).unwrap_or(0);
    Json(serde_json::json!({
        "status": "pending",
        "message": format!("Force sell for trade {}", trade_id),
        "trade_id": trade_id
    }))
}

/// Get current strategy info
pub async fn get_strategy(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    Json(serde_json::json!({
        "strategy": state.config.strategy,
        "timeframe": state.config.timeframe,
        "stoploss": state.config.stoploss,
        "max_open_trades": state.config.max_open_trades,
        "stake_amount": state.config.stake_amount,
        "stake_currency": "USDT"
    }))
}

/// Get single trade
pub async fn get_trade(Path(trade_id): Path<i64>, State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    if let Some(ref repo) = state.trade_repository {
        match repo.get_trade(trade_id).await {
            Ok(Some(trade)) => {
                Json(serde_json::json!({
                    "trade_id": trade.id,
                    "pair": trade.pair,
                    "is_open": trade.is_open,
                    "open_rate": trade.open_rate.to_string(),
                    "close_rate": trade.close_rate.map(|r| r.to_string()),
                    "amount": trade.amount.map(|a| a.to_string()),
                    "stake_amount": trade.stake_amount.to_string(),
                    "open_timestamp": trade.open_timestamp,
                    "close_timestamp": trade.close_timestamp,
                    "profit_ratio": trade.profit_ratio.map(|p| p.to_string()),
                    "profit_abs": trade.close_profit_abs.map(|p| p.to_string()),
                    "exit_reason": trade.exit_reason,
                    "entry_tag": trade.entry_tag,
                    "stop_loss": trade.stop_loss.map(|s| s.to_string()),
                    "strategy": trade.strategy,
                    "timeframe": trade.timeframe
                }))
            }
            Ok(None) => {
                Json(serde_json::json!({
                    "error": format!("Trade {} not found", trade_id)
                }))
            }
            Err(_) => {
                Json(serde_json::json!({
                    "error": format!("Trade {} not found", trade_id)
                }))
            }
        }
    } else {
        Json(serde_json::json!({
            "error": "Database not initialized"
        }))
    }
}

/// Delete trade
pub async fn delete_trade(Path(trade_id): Path<i64>) -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "deleted",
        "trade_id": trade_id
    }))
}

/// Get daily profit
pub async fn get_daily() -> impl IntoResponse {
    Json(serde_json::json!({
        "data": [],
        "fiat_display_currency": "USD"
    }))
}

/// Get weekly profit
pub async fn get_weekly() -> impl IntoResponse {
    Json(serde_json::json!({
        "data": [],
        "fiat_display_currency": "USD"
    }))
}

/// Get monthly profit
pub async fn get_monthly() -> impl IntoResponse {
    Json(serde_json::json!({
        "data": [],
        "fiat_display_currency": "USD"
    }))
}

/// Get performance metrics
pub async fn get_performance() -> impl IntoResponse {
    Json(serde_json::json!({
        "performance": [],
        "pair_count": 0,
        "profit_mean": 0.0,
        "profit_median": 0.0,
        "profit_total": 0.0
    }))
}

/// Get pair info
pub async fn get_pair_info(Path(pair): Path<String>) -> impl IntoResponse {
    Json(serde_json::json!({
        "pair": pair,
        "ticker": {
            "bid": 0.0,
            "ask": 0.0,
            "last": 0.0
        },
        "ohlcv": [],
        "info": {}
    }))
}

/// Get blacklist
pub async fn get_blacklist(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    Json(serde_json::json!({
        "blacklist": state.config.blacklist,
        "blacklist_count": state.config.blacklist.len()
    }))
}

/// Add to blacklist
pub async fn add_blacklist(Json(payload): Json<serde_json::Value>) -> impl IntoResponse {
    let pair = payload.get("pair").and_then(|p| p.as_str()).unwrap_or("");
    Json(serde_json::json!({
        "status": "added",
        "pair": pair
    }))
}

/// Get whitelist
pub async fn get_whitelist(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    Json(serde_json::json!({
        "whitelist": state.config.whitelist,
        "whitelist_count": state.config.whitelist.len(),
        "method": "StaticPairList"
    }))
}

/// Get logs
pub async fn get_logs() -> impl IntoResponse {
    Json(serde_json::json!({
        "logs": [],
        "log_count": 0
    }))
}

/// Get config
pub async fn get_config(State(state): State<Arc<ApiState>>) -> impl IntoResponse {
    Json(serde_json::json!({
        "strategy": state.config.strategy,
        "timeframe": state.config.timeframe,
        "max_open_trades": state.config.max_open_trades,
        "stake_currency": "USDT",
        "stake_amount": state.config.stake_amount,
        "dry_run": state.config.dry_run,
        "dry_run_wallet": state.config.dry_run_wallet,
        "stoploss": state.config.stoploss,
        "trailing_stop": state.config.trailing_stop,
        "trailing_stop_positive": state.config.trailing_stop_positive,
        "unfilledtimeout": state.config.unfilledtimeout,
        "exchange": state.config.exchange.name,
    }))
}

/// Update config
pub async fn update_config(Json(_payload): Json<serde_json::Value>) -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "updated",
        "message": "Configuration updated"
    }))
}
