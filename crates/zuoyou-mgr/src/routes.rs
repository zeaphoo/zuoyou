use axum::{
    extract::{Path, State},
    http::{StatusCode, Method, HeaderMap, Request},
    response::IntoResponse,
    Json,
    body::Body,
};
use crate::db;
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
