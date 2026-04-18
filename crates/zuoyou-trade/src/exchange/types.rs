use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Ticker information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ticker {
    pub symbol: String,
    pub timestamp: Option<i64>,
    pub datetime: Option<String>,
    pub high: Option<Decimal>,
    pub low: Option<Decimal>,
    pub bid: Option<Decimal>,
    pub bid_volume: Option<Decimal>,
    pub ask: Option<Decimal>,
    pub ask_volume: Option<Decimal>,
    pub last: Option<Decimal>,
    pub close: Option<Decimal>,
    pub base_volume: Option<Decimal>,
    pub quote_volume: Option<Decimal>,
    /// 24h price change percentage (e.g. 2.5 = +2.5%)
    pub percentage: Option<Decimal>,
}

/// Ticker as f64 fields for pairlist calculations
#[derive(Debug, Clone, Default)]
pub struct TickerF64 {
    pub symbol: String,
    pub bid: Option<f64>,
    pub ask: Option<f64>,
    pub last: Option<f64>,
    pub base_volume: Option<f64>,
    pub quote_volume: Option<f64>,
    pub percentage: Option<f64>,
}

impl From<Ticker> for TickerF64 {
    fn from(t: Ticker) -> Self {
        fn d2f(d: Option<Decimal>) -> Option<f64> { d.and_then(|v| v.try_into().ok()) }
        Self {
            symbol: t.symbol,
            bid: d2f(t.bid),
            ask: d2f(t.ask),
            last: d2f(t.last.or(t.close)),
            base_volume: d2f(t.base_volume),
            quote_volume: d2f(t.quote_volume),
            percentage: d2f(t.percentage),
        }
    }
}

/// Order Book
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBook {
    pub symbol: String,
    pub bids: Vec<(Decimal, Decimal)>, // price, amount
    pub asks: Vec<(Decimal, Decimal)>,
    pub timestamp: Option<i64>,
    pub datetime: Option<String>,
}

/// OHLCV candle
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OHLCV {
    pub timestamp: i64,
    pub datetime: String,
    pub open: Decimal,
    pub high: Decimal,
    pub low: Decimal,
    pub close: Decimal,
    pub volume: Decimal,
    // Strategy signals
    pub enter_signal: i32,
    pub exit_signal: i32,
    pub enter_tag: Option<String>,
    pub exit_tag: Option<String>,
}

/// Order
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: String,
    pub client_order_id: Option<String>,
    pub symbol: String,
    pub order_type: String,
    pub side: String,
    pub amount: Decimal,
    pub price: Option<Decimal>,
    pub average: Option<Decimal>,
    pub cost: Option<Decimal>,
    pub filled: Option<Decimal>,
    pub remaining: Option<Decimal>,
    pub status: String,
    pub timestamp: Option<i64>,
    pub datetime: Option<String>,
    pub fee: Option<Fee>,
    pub trades: Option<Vec<Trade>>,
}

impl std::fmt::Display for Order {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Order({} {} {} @ {:?})", self.id, self.side, self.symbol, self.price)
    }
}

/// Trade
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub id: String,
    pub symbol: String,
    pub order_id: Option<String>,
    pub timestamp: i64,
    pub datetime: String,
    pub side: String,
    pub price: Decimal,
    pub amount: Decimal,
    pub cost: Decimal,
    pub fee: Option<Fee>,
}

/// Fee
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fee {
    pub cost: Decimal,
    pub currency: String,
    pub rate: Option<Decimal>,
}

/// Balance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Balance {
    pub free: Decimal,
    pub used: Decimal,
    pub total: Decimal,
}

/// Position
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub symbol: String,
    pub side: String,
    pub contracts: Decimal,
    pub contract_size: Option<Decimal>,
    pub entry_price: Option<Decimal>,
    pub mark_price: Option<Decimal>,
    pub liquidation_price: Option<Decimal>,
    pub leverage: Option<Decimal>,
    pub percentage: Option<Decimal>,
    pub unrealized_pnl: Option<Decimal>,
    pub realized_pnl: Option<Decimal>,
}

/// Market information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Market {
    pub symbol: String,
    pub base: String,
    pub quote: String,
    pub r#type: String,  // spot, future, swap, margin, option
    pub active: bool,
    pub precision: MarketPrecision,
    pub limits: MarketLimits,
    pub contract_size: Option<Decimal>,
    pub linear: Option<bool>,
    pub inverse: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketPrecision {
    pub amount: Option<Decimal>,
    pub price: Option<Decimal>,
    pub cost: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketLimits {
    pub amount: Option<PriceLimits>,
    pub price: Option<PriceLimits>,
    pub cost: Option<PriceLimits>,
    pub leverage: Option<PriceLimits>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceLimits {
    pub min: Option<Decimal>,
    pub max: Option<Decimal>,
}

/// Timeframe
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Timeframe {
    #[serde(rename = "1m")]
    M1,
    #[serde(rename = "3m")]
    M3,
    #[serde(rename = "5m")]
    M5,
    #[serde(rename = "15m")]
    M15,
    #[serde(rename = "30m")]
    M30,
    #[serde(rename = "1h")]
    H1,
    #[serde(rename = "2h")]
    H2,
    #[serde(rename = "4h")]
    H4,
    #[serde(rename = "6h")]
    H6,
    #[serde(rename = "8h")]
    H8,
    #[serde(rename = "12h")]
    H12,
    #[serde(rename = "1d")]
    D1,
    #[serde(rename = "3d")]
    D3,
    #[serde(rename = "1w")]
    W1,
    #[serde(rename = "1M")]
    M1M,
}

impl ToString for Timeframe {
    fn to_string(&self) -> String {
        match self {
            Timeframe::M1 => "1m".to_string(),
            Timeframe::M3 => "3m".to_string(),
            Timeframe::M5 => "5m".to_string(),
            Timeframe::M15 => "15m".to_string(),
            Timeframe::M30 => "30m".to_string(),
            Timeframe::H1 => "1h".to_string(),
            Timeframe::H2 => "2h".to_string(),
            Timeframe::H4 => "4h".to_string(),
            Timeframe::H6 => "6h".to_string(),
            Timeframe::H8 => "8h".to_string(),
            Timeframe::H12 => "12h".to_string(),
            Timeframe::D1 => "1d".to_string(),
            Timeframe::D3 => "3d".to_string(),
            Timeframe::W1 => "1w".to_string(),
            Timeframe::M1M => "1M".to_string(),
        }
    }
}
