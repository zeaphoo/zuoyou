// API request/response schemas
use serde::{Deserialize, Serialize};

/// Generic API response
#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub status: String,
    pub data: Option<T>,
    pub message: Option<String>,
}

/// Bot status response
#[derive(Debug, Serialize, Deserialize)]
pub struct StatusResponse {
    pub state: String,
    pub strategy: String,
    pub dry_run: bool,
    pub stake_currency: String,
    pub stake_amount: String,
    pub max_open_trades: usize,
    pub timeframe: String,
}

/// Trade information
#[derive(Debug, Serialize, Deserialize)]
pub struct TradeResponse {
    pub trades: Vec<serde_json::Value>,
    pub trades_count: usize,
    pub total_trades: usize,
}

/// Profit statistics
#[derive(Debug, Serialize, Deserialize)]
pub struct ProfitResponse {
    pub profit_closed_coin: f64,
    pub profit_closed_pct: f64,
    pub profit_all_coin: f64,
    pub profit_all_pct: f64,
    pub trade_count: usize,
}

/// Balance information
#[derive(Debug, Serialize, Deserialize)]
pub struct BalanceResponse {
    pub currencies: Vec<CurrencyBalance>,
    pub total: f64,
    pub symbol: String,
    pub value: f64,
    pub stake: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CurrencyBalance {
    pub currency: String,
    pub free: f64,
    pub balance: f64,
    pub used: f64,
    pub est_stake: f64,
    pub stake: String,
    pub side: String,
    pub is_position: bool,
    pub position: f64,
}
