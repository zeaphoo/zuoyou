use async_trait::async_trait;
use rust_decimal::Decimal;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use crate::exchange::types::*;
use crate::exchange::features::{ExchangeFeatures, ExchangeValidator};
use crate::errors::Result;
use chrono::{DateTime, Utc};

/// Exchange trait - unified interface for all exchanges
#[async_trait]
pub trait Exchange: Send + Sync {
    /// Get exchange ID
    fn id(&self) -> &str;
    
    /// Get exchange name
    fn name(&self) -> &str {
        self.id()
    }
    
    /// Check if exchange has private API
    fn has_private_api(&self) -> bool;
    
    /// Fetch ticker for a symbol
    async fn fetch_ticker(&self, symbol: &str) -> Result<Ticker>;
    
    /// Fetch tickers for multiple symbols
    async fn fetch_tickers(&self, symbols: Option<&[String]>) -> Result<HashMap<String, Ticker>>;
    
    /// Fetch order book
    async fn fetch_order_book(&self, symbol: &str, limit: Option<usize>) -> Result<OrderBook>;
    
    /// Fetch OHLCV data
    async fn fetch_ohlcv(
        &self,
        symbol: &str,
        timeframe: &str,
        since: Option<i64>,
        limit: Option<usize>,
    ) -> Result<Vec<OHLCV>>;
    
    /// Fetch markets
    async fn fetch_markets(&self) -> Result<Vec<Market>>;
    
    /// Get market for a symbol
    async fn market(&self, symbol: &str) -> Result<Market>;
    
    /// Get rate for entry/exit
    async fn get_rate(&self, pair: &str, side: &str, is_short: bool, refresh: bool) -> Result<Decimal>;
    
    /// Create order
    async fn create_order(
        &self,
        symbol: &str,
        order_type: &str,
        side: &str,
        amount: Decimal,
        price: Option<Decimal>,
        params: Option<HashMap<String, serde_json::Value>>,
        leverage: Option<Decimal>,
        initial_order: bool,
    ) -> Result<Order>;
    
    /// Cancel order
    async fn cancel_order(&self, id: &str, symbol: Option<&str>) -> Result<Order>;
    
    /// Fetch order
    async fn fetch_order(&self, id: &str, symbol: Option<&str>) -> Result<Order>;
    
    /// Fetch open orders
    async fn fetch_open_orders(&self, symbol: Option<&str>) -> Result<Vec<Order>>;
    
    /// Fetch closed orders
    async fn fetch_closed_orders(&self, symbol: Option<&str>) -> Result<Vec<Order>>;
    
    /// Fetch balance
    async fn fetch_balance(&self) -> Result<HashMap<String, Balance>>;
    
    /// Fetch positions
    async fn fetch_positions(&self, symbols: Option<&[String]>) -> Result<Vec<Position>>;
    
    /// Set leverage
    async fn set_leverage(&self, leverage: Decimal, symbol: &str) -> Result<()>;
    
    /// Fetch my trades
    async fn fetch_my_trades(&self, symbol: Option<&str>, since: Option<i64>, limit: Option<usize>) -> Result<Vec<Trade>>;
    
    /// Fetch public trades for a symbol (exchange-wide, not account-specific)
    async fn fetch_trades(&self, symbol: &str, since: Option<i64>, limit: Option<usize>) -> Result<Vec<Trade>>;
    
    /// Get timeframe in milliseconds
    fn timeframe_to_millis(&self, timeframe: &str) -> u64;
    
    /// Get fee for a symbol
    async fn get_fee(&self, symbol: &str, taker_or_maker: &str) -> Result<Decimal>;
    
    /// Get pair base currency
    async fn get_pair_base_currency(&self, pair: &str) -> Result<String>;
    
    /// Get funding fees
    async fn get_funding_fees(&self, pair: &str, amount: Decimal, is_short: bool, open_date: DateTime<Utc>) -> Result<Decimal>;

    /// Fetch current funding rate
    async fn fetch_funding_rate(&self, pair: &str) -> Result<Decimal>;
    
    /// Get max leverage for a pair
    async fn get_max_leverage(&self, pair: &str, stake_amount: Decimal) -> Result<Decimal>;
    
    /// Get min pair stake amount
    async fn get_min_pair_stake_amount(&self, pair: &str, price: Decimal, stoploss: f64, leverage: Decimal) -> Result<Decimal>;
    
    /// Get max pair stake amount
    async fn get_max_pair_stake_amount(&self, pair: &str, price: Decimal, leverage: Decimal) -> Result<Decimal>;
    
    /// Get precision amount
    fn get_precision_amount(&self, pair: &str) -> Option<Decimal>;
    
    /// Get precision price
    fn get_precision_price(&self, pair: &str) -> Option<Decimal>;
    
    /// Get contract size for a pair
    fn get_contract_size(&self, pair: &str) -> Decimal;
    
    /// Fetch liquidation price for a pair
    async fn fetch_liquidation_price(&self, pair: &str, is_short: bool) -> Result<Decimal>;
    
    /// Get rates for both entry and exit
    async fn get_rates(&self, pair: &str, refresh: bool, is_short: bool) -> Result<(Decimal, Decimal)>;
    
    /// Fetch L2 order book with depth
    async fn fetch_l2_order_book(&self, symbol: &str, limit: Option<usize>) -> Result<OrderBook>;
    
    /// Convert amount to contract precision
    fn amount_to_contract_precision(&self, pair: &str, amount: Decimal) -> Decimal;
    
    /// Convert price to precision
    fn price_to_precision(&self, pair: &str, price: Decimal) -> Decimal;
    
    /// Fetch leverage tiers for all pairs or a specific pair
    /// Returns dict of pair -> list of leverage tier info
    async fn fetch_leverage_tiers(&self, symbols: Option<&[String]>) -> Result<HashMap<String, Vec<LeverageTierInfo>>>;
    
    /// Fetch funding rate history
    async fn fetch_funding_rate_history(
        &self,
        symbol: &str,
        since: Option<i64>,
        limit: Option<usize>,
    ) -> Result<Vec<FundingRateHistory>>;
    
    /// Get market type (spot/futures/margin)
    fn get_market_type(&self, pair: &str) -> MarketType;
    
    /// Convert timeframe string to minutes
    fn timeframe_to_minutes(&self, timeframe: &str) -> u64;
    
    /// Convert timeframe string to next candle date
    fn timeframe_to_next_date(&self, timeframe: &str, date: Option<DateTime<Utc>>) -> DateTime<Utc>;
    
    /// Convert timeframe string to previous candle date
    fn timeframe_to_prev_date(&self, timeframe: &str, date: Option<DateTime<Utc>>) -> DateTime<Utc>;
    
    /// Check if exchange has specific capability
    fn exchange_has(&self, feature: &str) -> bool;
    
    /// Get exchange-specific options/configuration
    fn get_exchange_options(&self) -> HashMap<String, serde_json::Value>;
    
    /// Get exchange features configuration
    fn get_features(&self) -> ExchangeFeatures;
    
    /// Get exchange validator
    fn get_validator(&self) -> ExchangeValidator;
    
    /// Validate timeframe configuration
    fn validate_timeframe(&self, timeframe: &str) -> Result<()>;
    
    /// Validate order types configuration
    fn validate_ordertypes(&self, order_types: &HashMap<String, String>) -> Result<()>;
    
    /// Validate order time in force configuration
    fn validate_order_time_in_force(&self, time_in_force: &HashMap<String, String>) -> Result<()>;
}

/// Leverage tier information
#[derive(Debug, Clone)]
pub struct LeverageTierInfo {
    pub tier: u32,
    pub min_notional: Decimal,
    pub max_notional: Decimal,
    pub maintenance_margin_rate: Decimal,
    pub maintenance_margin_amount: Option<Decimal>,
    pub max_leverage: Decimal,
}

/// Funding rate history entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundingRateHistory {
    pub symbol: String,
    pub funding_rate: Decimal,
    pub timestamp: i64,
    pub datetime: DateTime<Utc>,
}

/// Market type enumeration
#[derive(Debug, Clone, PartialEq)]
pub enum MarketType {
    Spot,
    Futures,
    Margin,
    Swap,
    Option,
}
