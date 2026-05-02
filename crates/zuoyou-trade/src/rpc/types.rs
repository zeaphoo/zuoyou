use serde::{Serialize, Deserialize};
use rust_decimal::Decimal;

/// RPC message types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RPCSendMsg {
    pub msg_type: String,
    pub data: serde_json::Value,
}

/// RPC message types - mirrors Freqtrade's RPC message types
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RPCMessageType {
    Status,
    Warning,
    Exception,
    Startup,
    Entry,
    EntryFill,
    Exit,
    ExitFill,
    ExitCancel,
    EntryCancel,
    ProtectionTrigger,
    StoplossOnExchange,
    NewCandle,
}

impl ToString for RPCMessageType {
    fn to_string(&self) -> String {
        match self {
            Self::Status => "status".to_string(),
            Self::Warning => "warning".to_string(),
            Self::Exception => "exception".to_string(),
            Self::Startup => "startup".to_string(),
            Self::Entry => "entry".to_string(),
            Self::EntryFill => "entry_fill".to_string(),
            Self::Exit => "exit".to_string(),
            Self::ExitFill => "exit_fill".to_string(),
            Self::ExitCancel => "exit_cancel".to_string(),
            Self::EntryCancel => "entry_cancel".to_string(),
            Self::ProtectionTrigger => "protection_trigger".to_string(),
            Self::StoplossOnExchange => "stoploss_on_exchange".to_string(),
            Self::NewCandle => "new_candle".to_string(),
        }
    }
}

/// RPC message - a complete message to send via RPC
#[derive(Debug, Clone)]
pub struct RPCMessage {
    pub msg_type: RPCMessageType,
    pub data: std::collections::HashMap<String, String>,
}

impl RPCMessage {
    pub fn new(msg_type: RPCMessageType) -> Self {
        Self {
            msg_type,
            data: std::collections::HashMap::new(),
        }
    }

    pub fn with(mut self, key: &str, value: &str) -> Self {
        self.data.insert(key.to_string(), value.to_string());
        self
    }
}

/// Status response
#[derive(Debug, Serialize, Deserialize)]
pub struct StatusResponse {
    pub state: String,
    pub running: bool,
    pub strategy: String,
    pub strategy_version: String,
}

/// Trade response
#[derive(Debug, Serialize, Deserialize)]
pub struct TradeResponse {
    pub trade_id: i64,
    pub pair: String,
    pub base_currency: String,
    pub quote_currency: String,
    pub is_open: bool,
    pub open_rate: Decimal,
    pub close_rate: Option<Decimal>,
    pub amount: Decimal,
    pub stake_amount: Decimal,
    pub profit_ratio: Option<Decimal>,
    pub profit_abs: Option<Decimal>,
    pub open_timestamp: i64,
    pub close_timestamp: Option<i64>,
}

/// Profit response
#[derive(Debug, Serialize, Deserialize)]
pub struct ProfitResponse {
    pub profit_closed_coin: Decimal,
    pub profit_closed_percent: Decimal,
    pub profit_all_coin: Decimal,
    pub profit_all_percent: Decimal,
    pub trade_count: usize,
    pub closed_trade_count: usize,
    pub first_trade_timestamp: Option<i64>,
    pub latest_trade_timestamp: Option<i64>,
    pub avg_duration: Option<String>,
}

/// Balance response
#[derive(Debug, Serialize, Deserialize)]
pub struct BalanceResponse {
    pub currencies: Vec<BalanceCurrency>,
    pub total: Decimal,
    pub symbol: String,
    pub value: Decimal,
    pub stake: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BalanceCurrency {
    pub currency: String,
    pub free: Decimal,
    pub balance: Decimal,
    pub used: Decimal,
    pub est_stake: Decimal,
    pub stake: String,
    pub side: String,
    pub is_position: bool,
    pub position: Decimal,
}

/// Performance entry
#[derive(Debug, Serialize, Deserialize)]
pub struct PerformanceEntry {
    pub pair: String,
    pub profit: Decimal,
    pub profit_ratio: Decimal,
    pub count: usize,
}

/// Daily profit
#[derive(Debug, Serialize, Deserialize)]
pub struct DailyProfit {
    pub date: String,
    pub abs_profit: Decimal,
    pub fiat_value: Decimal,
    pub profit_rate: Decimal,
}

/// Count response
#[derive(Debug, Serialize, Deserialize)]
pub struct CountResponse {
    pub current: usize,
    pub max: usize,
    pub total_stake: Decimal,
}

