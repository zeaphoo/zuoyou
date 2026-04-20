//! DTOs mirroring `zuoyou-mgr`'s `models.rs`.
//!
//! Only the fields the console UI actually reads are declared. Everything is
//! `Deserialize` because the console is a read/write client, not the owner of
//! the schema.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct TradingAgent {
    pub id: String,
    pub name: String,
    pub symbol: String,
    pub status: String,
    #[serde(default)]
    pub description: Option<String>,
    pub architecture: String,
    pub directory: String,
    #[serde(default)]
    pub parameters: Option<String>,
    #[serde(default)]
    pub env_vars: Option<String>,
    #[serde(default)]
    pub runtime: Option<String>,
    #[serde(default)]
    pub config: Option<String>,
    #[serde(default)]
    pub last_error: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TradeRecord {
    pub id: String,
    pub agent_id: String,
    pub symbol: String,
    pub side: String,
    pub price: f64,
    pub quantity: f64,
    #[serde(default)]
    pub fee: Option<f64>,
    #[serde(default)]
    pub pnl: Option<f64>,
    pub status: String,
    pub executed_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AgentSummary {
    pub total_agents: i64,
    pub running_agents: i64,
    pub stopped_agents: i64,
    pub error_agents: i64,
    pub freqtrade_agents: i64,
    pub custom_agents: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TradingSummary {
    pub total_trades: i64,
    pub total_volume: f64,
    pub total_pnl: f64,
    pub win_rate: f64,
    pub avg_pnl_per_trade: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DashboardData {
    pub agents: AgentSummary,
    pub trading: TradingSummary,
    pub recent_trades: Vec<TradeRecord>,
    pub agent_states: Vec<TradingAgent>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UserInfo {
    pub id: String,
    pub username: String,
    #[serde(default)]
    pub email: Option<String>,
    pub role: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: UserInfo,
}

#[derive(Debug, Serialize)]
pub struct LoginRequest<'a> {
    pub username: &'a str,
    pub password: &'a str,
}

#[derive(Debug, Serialize, Default)]
pub struct CreateAgentRequest {
    pub name: String,
    pub symbol: String,
    pub directory: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub architecture: Option<String>,
}

#[derive(Debug, Serialize, Default)]
pub struct UpdateAgentRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub env_vars: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FreqtradeStatus {
    #[serde(default)]
    pub running: bool,
    #[serde(default)]
    pub pid: Option<i64>,
    #[serde(default)]
    pub message: Option<String>,
}
