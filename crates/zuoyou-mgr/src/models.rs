use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingAgent {
    pub id: String,
    pub name: String,
    pub symbol: String,
    pub status: String,
    // Configuration fields
    pub description: Option<String>,
    pub architecture: String,
    pub directory: String,
    pub parameters: Option<String>,
    pub env_vars: Option<String>,
    pub runtime: Option<String>,
    pub dependencies: Option<String>,
    // Instance fields
    pub config: Option<String>,
    pub last_error: Option<String>,
    // Metadata
    pub is_active: Option<i64>,
    pub created_by: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TradeRecord {
    pub id: String,
    pub agent_id: String,
    pub symbol: String,
    pub side: String,
    pub price: f64,
    pub quantity: f64,
    pub fee: Option<f64>,
    pub pnl: Option<f64>,
    pub status: String,
    pub executed_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PerformanceMetric {
    pub id: i64,
    pub agent_id: String,
    pub date: String,
    pub total_trades: Option<i64>,
    pub winning_trades: Option<i64>,
    pub losing_trades: Option<i64>,
    pub total_pnl: Option<f64>,
    pub win_rate: Option<f64>,
    pub max_drawdown: Option<f64>,
    pub sharpe_ratio: Option<f64>,
    pub created_at: String,
}

// DTOs for API requests
#[derive(Debug, Deserialize)]
pub struct CreateAgentRequest {
    pub name: String,
    pub symbol: String,
    pub description: Option<String>,
    pub architecture: Option<String>,
    pub directory: String,
    pub parameters: Option<String>,
    pub env_vars: Option<String>,
    pub runtime: Option<String>,
    pub dependencies: Option<String>,
    pub config: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAgentRequest {
    pub name: Option<String>,
    pub status: Option<String>,
    pub description: Option<String>,
    pub parameters: Option<String>,
    pub env_vars: Option<String>,
    pub config: Option<String>,
    pub last_error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AgentSummary {
    pub total_agents: i64,
    pub running_agents: i64,
    pub stopped_agents: i64,
    pub error_agents: i64,
    pub freqtrade_agents: i64,
    pub custom_agents: i64,
}

#[derive(Debug, Serialize)]
pub struct TradingSummary {
    pub total_trades: i64,
    pub total_volume: f64,
    pub total_pnl: f64,
    pub win_rate: f64,
    pub avg_pnl_per_trade: f64,
}

#[derive(Debug, Serialize)]
pub struct DashboardData {
    pub agents: AgentSummary,
    pub trading: TradingSummary,
    pub recent_trades: Vec<TradeRecord>,
    pub agent_states: Vec<TradingAgent>,
}

// User model for authentication
#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
    pub password_hash: String,
    pub email: Option<String>,
    pub role: String,
    pub is_active: i64,
    pub last_login: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

// Auth DTOs
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: UserInfo,
}

#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub id: String,
    pub username: String,
    pub email: Option<String>,
    pub role: String,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct CreateUserRequest {
    pub username: String,
    pub password: String,
    pub email: Option<String>,
    pub role: Option<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct UpdateUserRequest {
    pub email: Option<String>,
    pub role: Option<String>,
    pub is_active: Option<bool>,
}

// JWT Claims
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,  // user id
    pub username: String,
    pub role: String,
    pub exp: usize,   // expiration time
}
