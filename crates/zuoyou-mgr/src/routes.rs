use axum::{
    body::Body,
    extract::{Path, Query, State},
    http::{HeaderMap, Method, Request, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;

use crate::db;
use crate::freqtrade::FtRestClient;
use crate::models::*;
use crate::state::AppState;

pub async fn get_dashboard(
    State(state): State<AppState>,
) -> Result<Json<DashboardData>, (StatusCode, String)> {
    let data = db::get_dashboard_data(&state.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(data))
}

pub async fn list_agents(
    State(state): State<AppState>,
) -> Result<Json<Vec<TradingAgent>>, (StatusCode, String)> {
    let agents = db::get_all_agents(&state.pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(agents))
}

pub async fn get_agent(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<TradingAgent>, (StatusCode, String)> {
    let agent = db::get_agent_by_id(&state.pool, &id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    match agent {
        Some(a) => Ok(Json(a)),
        None => Err((StatusCode::NOT_FOUND, "Agent not found".to_string())),
    }
}

pub async fn create_agent(
    State(state): State<AppState>,
    Json(request): Json<CreateAgentRequest>,
) -> Result<(StatusCode, Json<TradingAgent>), (StatusCode, String)> {
    let agent = db::create_agent(&state.pool, request)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok((StatusCode::CREATED, Json(agent)))
}

pub async fn update_agent(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<UpdateAgentRequest>,
) -> Result<Json<TradingAgent>, (StatusCode, String)> {
    let agent = db::update_agent(&state.pool, &id, request)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    match agent {
        Some(a) => Ok(Json(a)),
        None => Err((StatusCode::NOT_FOUND, "Agent not found".to_string())),
    }
}

pub async fn delete_agent(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, (StatusCode, String)> {
    let deleted = db::delete_agent(&state.pool, &id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((StatusCode::NOT_FOUND, "Agent not found".to_string()))
    }
}

pub async fn get_trades(
    State(state): State<AppState>,
) -> Result<Json<Vec<TradeRecord>>, (StatusCode, String)> {
    let trades = db::get_recent_trades(&state.pool, 100)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(trades))
}

pub async fn get_agent_trades_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<TradeRecord>>, (StatusCode, String)> {
    let trades = db::get_agent_trades(&state.pool, &id, 100)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(trades))
}

pub async fn get_agent_performance_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<PerformanceMetric>>, (StatusCode, String)> {
    let metrics = db::get_agent_performance(&state.pool, &id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(metrics))
}

// Authentication handlers
use crate::auth::{generate_token, verify_password, verify_token};
use crate::models::{LoginRequest, LoginResponse, UserInfo};

pub async fn login(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, String)> {
    // Find user by username
    let user = db::get_user_by_username(&state.pool, &request.username)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Check if user exists
    let user = match user {
        Some(u) => u,
        None => return Err((StatusCode::UNAUTHORIZED, "Invalid credentials".to_string())),
    };

    // Verify password
    let password_valid = verify_password(&request.password, &user.password_hash)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if !password_valid {
        return Err((StatusCode::UNAUTHORIZED, "Invalid credentials".to_string()));
    }

    // Update last login
    db::update_user_last_login(&state.pool, &user.id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // Generate JWT token
    let token = generate_token(&user.id, &user.username, &user.role)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let response = LoginResponse {
        token,
        user: UserInfo {
            id: user.id,
            username: user.username,
            email: user.email,
            role: user.role,
        },
    };

    Ok(Json(response))
}

pub async fn logout() -> StatusCode {
    // For JWT-based auth, logout is handled client-side by removing the token
    // Server-side could implement token blacklisting if needed
    StatusCode::OK
}

pub async fn get_current_user(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
) -> Result<Json<UserInfo>, (StatusCode, String)> {
    // Extract token from Authorization header
    let auth_header = headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "));

    let token = match auth_header {
        Some(t) => t,
        None => return Err((StatusCode::UNAUTHORIZED, "Missing authorization token".to_string())),
    };

    // Verify token
    let claims = verify_token(token)
        .map_err(|e| (StatusCode::UNAUTHORIZED, format!("Invalid token: {}", e)))?;

    // Get user from database
    let user = db::get_user_by_id(&state.pool, &claims.sub)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let user = match user {
        Some(u) => u,
        None => return Err((StatusCode::UNAUTHORIZED, "User not found".to_string())),
    };

    let user_info = UserInfo {
        id: user.id,
        username: user.username,
        email: user.email,
        role: user.role,
    };

    Ok(Json(user_info))
}

pub async fn freqtrade_start(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<crate::freqtrade::FreqtradeStatus>, (StatusCode, String)> {
    let status = state.freqtrade.start_agent(&state.pool, &id).await?;
    Ok(Json(status))
}

pub async fn freqtrade_stop(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<crate::freqtrade::FreqtradeStatus>, (StatusCode, String)> {
    let status = state.freqtrade.stop_agent(&state.pool, &id).await?;
    Ok(Json(status))
}

pub async fn freqtrade_status(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<crate::freqtrade::FreqtradeStatus>, (StatusCode, String)> {
    let status = state.freqtrade.status(&state.pool, &id).await?;
    Ok(Json(status))
}

/// Freqtrade API Proxy Handler
/// 
/// This handler proxies requests from the frontend to the freqtrade instance.
/// URL pattern: /api/agents/:id/ft/*path
/// 
/// Example:
/// - Frontend calls: /api/agents/123/ft/status
/// - Proxies to: http://localhost:<freqtrade_port>/api/v1/status
/// 
/// TODO: Implement full proxy logic
/// - Get agent's freqtrade port from database
/// - Forward request to freqtrade instance
/// - Handle authentication (API key)
/// - Transform response if needed
pub async fn proxy_freqtrade(
    State(_state): State<AppState>,
    Path((agent_id, path)): Path<(String, String)>,
    method: Method,
    _headers: HeaderMap,
    _request: Request<Body>,
) -> impl IntoResponse {
    tracing::warn!(
        "Freqtrade API proxy called: agent_id={}, path={}, method={}",
        agent_id,
        path,
        method
    );
    
    // TODO: Implement proxy logic
    // 1. Get agent from database
    // 2. Get freqtrade port/url from agent config
    // 3. Forward request to freqtrade
    // 4. Return response
    
    // Placeholder response
    let placeholder_response = serde_json::json!({
        "error": "Freqtrade API proxy not yet implemented",
        "agent_id": agent_id,
        "path": path,
        "method": method.as_str(),
        "message": "This is a placeholder. Implement proxy logic in routes::proxy_freqtrade"
    });
    
    (StatusCode::NOT_IMPLEMENTED, Json(placeholder_response))
}

#[derive(Debug, Deserialize)]
pub struct LogsQuery {
    pub limit: Option<i64>,
}

/// Typed endpoint for freqtrade logs: `GET /api/agents/:id/logs?limit=N`.
pub async fn freqtrade_logs(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<LogsQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let client = ft_client_for(&state, &id).await?;
    let logs = client
        .logs(q.limit)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("freqtrade: {e}")))?
        .unwrap_or(serde_json::json!({ "logs": [] }));
    Ok(Json(logs))
}

/// Typed endpoint: open trades of the agent's freqtrade instance.
/// Maps to freqtrade's `/api/v1/status`.
pub async fn freqtrade_open_trades(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let client = ft_client_for(&state, &id).await?;
    let trades = client
        .status()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("freqtrade: {e}")))?
        .unwrap_or(serde_json::Value::Array(vec![]));
    Ok(Json(trades))
}

/// Typed endpoint: wallet balance of the agent's freqtrade instance.
pub async fn freqtrade_balance(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let client = ft_client_for(&state, &id).await?;
    let balance = client
        .balance()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("freqtrade: {e}")))?
        .unwrap_or(serde_json::json!({}));
    Ok(Json(balance))
}

#[derive(Debug, Deserialize)]
pub struct ClosedTradesQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Typed endpoint: closed trades of the agent's freqtrade instance.
/// Maps to freqtrade's `/api/v1/trades`.
pub async fn freqtrade_closed_trades(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<ClosedTradesQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let client = ft_client_for(&state, &id).await?;
    let trades = client
        .trades(q.limit, q.offset, None)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("freqtrade: {e}")))?
        .unwrap_or(serde_json::json!({"trades": [], "total_trades": 0}));
    Ok(Json(trades))
}

#[derive(Debug, Deserialize)]
pub struct ForceExitBody {
    pub trade_id: String,
    pub ordertype: Option<String>,
    pub amount: Option<f64>,
}

/// Typed endpoint: force-exit a trade. Maps to freqtrade's `/api/v1/forceexit`.
pub async fn freqtrade_forceexit(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<ForceExitBody>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let client = ft_client_for(&state, &id).await?;
    let resp = client
        .forceexit(&body.trade_id, body.ordertype.as_deref(), body.amount)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("freqtrade: {e}")))?
        .unwrap_or(serde_json::json!({}));
    Ok(Json(resp))
}

/// Typed endpoint: per-pair performance summary.
pub async fn freqtrade_performance(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let client = ft_client_for(&state, &id).await?;
    let perf = client
        .performance()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("freqtrade: {e}")))?
        .unwrap_or(serde_json::Value::Array(vec![]));
    Ok(Json(perf))
}

/// Typed endpoint: current whitelist.
pub async fn freqtrade_whitelist(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let client = ft_client_for(&state, &id).await?;
    let wl = client
        .whitelist()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("freqtrade: {e}")))?
        .unwrap_or(serde_json::json!({"whitelist": [], "length": 0}));
    Ok(Json(wl))
}

/// Typed endpoint: freqtrade's running config (strategy, stake, timeframe…).
pub async fn freqtrade_show_config(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let client = ft_client_for(&state, &id).await?;
    let cfg = client
        .show_config()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("freqtrade: {e}")))?
        .unwrap_or(serde_json::json!({}));
    Ok(Json(cfg))
}

/// Typed endpoint: ask the running freqtrade to reload its JSON config.
pub async fn freqtrade_reload_config(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let client = ft_client_for(&state, &id).await?;
    let resp = client
        .reload_config()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("freqtrade: {e}")))?
        .unwrap_or(serde_json::json!({}));
    Ok(Json(resp))
}

#[derive(Debug, Deserialize)]
pub struct CandlesQuery {
    pub pair: String,
    pub timeframe: String,
    pub limit: Option<i64>,
}

/// Typed endpoint: OHLCV candles for a pair/timeframe.
pub async fn freqtrade_pair_candles(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<CandlesQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let client = ft_client_for(&state, &id).await?;
    let candles = client
        .pair_candles(&q.pair, &q.timeframe, q.limit, None)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("freqtrade: {e}")))?
        .unwrap_or(serde_json::json!({}));
    Ok(Json(candles))
}

/// Typed endpoint: cumulative profit of the agent's freqtrade instance.
pub async fn freqtrade_profit(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let client = ft_client_for(&state, &id).await?;
    let profit = client
        .profit()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, format!("freqtrade: {e}")))?
        .unwrap_or(serde_json::json!({}));
    Ok(Json(profit))
}

/// Build a freqtrade REST client for the given agent id by parsing its
/// `config` JSON. Returns an HTTP-appropriate error if the agent doesn't
/// exist or doesn't have a REST config.
async fn ft_client_for(
    state: &AppState,
    id: &str,
) -> Result<FtRestClient, (StatusCode, String)> {
    let agent = db::get_agent_by_id(&state.pool, id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| (StatusCode::NOT_FOUND, "Agent not found".to_string()))?;

    let (server_url, username, password) =
        parse_api_config(agent.config.as_deref()).ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                "Agent has no freqtrade REST config (expected server_url in agent.config)"
                    .to_string(),
            )
        })?;

    FtRestClient::new_default(server_url, username, password)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("ft client: {e}")))
}

fn parse_api_config(
    config: Option<&str>,
) -> Option<(String, Option<String>, Option<String>)> {
    let cfg = config?;
    let v: serde_json::Value = serde_json::from_str(cfg).ok()?;
    let server_url = v.get("server_url")?.as_str()?.to_string();
    let username = v
        .get("username")
        .and_then(|x| x.as_str())
        .map(str::to_string);
    let password = v
        .get("password")
        .and_then(|x| x.as_str())
        .map(str::to_string);
    Some((server_url, username, password))
}
