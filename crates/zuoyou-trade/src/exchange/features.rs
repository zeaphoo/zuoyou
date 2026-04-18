/// Exchange Features and Validation Module
/// 
/// This module provides exchange-specific feature detection and configuration validation,
/// similar to freqtrade's _ft_has system.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::errors::{Result, ZuoyouError};
use tracing::warn;

/// Exchange features configuration
/// Defines what capabilities an exchange supports
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExchangeFeatures {
    /// OHLCV/K线数据是否有历史记录
    pub ohlcv_has_history: bool,
    
    /// OHLCV每次请求的K线数量限制
    pub ohlcv_candle_limit: usize,
    
    /// 是否支持交易所止损单
    pub stoploss_on_exchange: bool,
    
    /// 支持的止损订单类型
    pub stoploss_order_types: HashMap<String, String>,
    
    /// 止损单查询是否需要特殊标志
    pub stoploss_query_requires_stop_flag: bool,
    
    /// 止损价格参数名称
    pub stop_price_param: String,
    
    /// 止损价格返回值名称
    pub stop_price_prop: String,
    
    /// 成交数据是否有历史记录
    pub trades_has_history: bool,
    
    /// Ticker数据是否包含买一卖一价格
    pub tickers_have_bid_ask: bool,
    
    /// Ticker数据是否包含价格
    pub tickers_have_price: bool,
    
    /// 订单簿L2限制范围
    pub l2_limit_range: Vec<usize>,
    
    /// 订单簿L2是否需要指定limit
    pub l2_limit_range_required: bool,
    
    /// 支持的时间效力策略
    pub order_time_in_force: Vec<String>,
    
    /// 市价单是否需要价格参数
    pub market_order_requires_price: bool,
    
    /// 是否启用WebSocket
    pub ws_enabled: bool,
    
    /// 是否总是需要API密钥（某些交易所公开数据也需要）
    pub always_require_api_keys: bool,
    
    /// 止损单是否阻塞资产
    pub stoploss_blocks_assets: bool,
    
    /// 资金费率K线限制
    pub funding_fee_candle_limit: usize,
    
    /// 下载数据时是否支持并行快速下载
    pub download_data_parallel_quick: bool,
    
    /// Exchange-specific overrides for capability checks
    pub exchange_has_overrides: HashMap<String, bool>,
}

impl Default for ExchangeFeatures {
    fn default() -> Self {
        Self {
            ohlcv_has_history: true,
            ohlcv_candle_limit: 1000, // Binance default
            stoploss_on_exchange: false,
            stoploss_order_types: HashMap::new(),
            stoploss_query_requires_stop_flag: false,
            stop_price_param: "stopPrice".to_string(),
            stop_price_prop: "stopPrice".to_string(),
            trades_has_history: true,
            tickers_have_bid_ask: true,
            tickers_have_price: true,
            l2_limit_range: vec![20, 50, 100],
            l2_limit_range_required: true,
            order_time_in_force: vec!["GTC".to_string()],
            market_order_requires_price: false,
            ws_enabled: false,
            always_require_api_keys: false,
            stoploss_blocks_assets: true,
            funding_fee_candle_limit: 500,
            download_data_parallel_quick: true,
            exchange_has_overrides: HashMap::new(),
        }
    }
}

impl ExchangeFeatures {
    /// Get Binance-specific features
    pub fn binance() -> Self {
        let mut stoploss_order_types = HashMap::new();
        stoploss_order_types.insert("limit".to_string(), "limit".to_string());
        stoploss_order_types.insert("market".to_string(), "market".to_string());
        
        Self {
            stoploss_on_exchange: true,
            stoploss_order_types,
            order_time_in_force: vec!["GTC".to_string(), "IOC".to_string(), "FOK".to_string()],
            ohlcv_candle_limit: 1000,
            trades_has_history: true,
            ws_enabled: false, // Binance WS not yet integrated
            ..Default::default()
        }
    }
    
    /// Get Bitget-specific features
    pub fn bitget() -> Self {
        let mut stoploss_order_types = HashMap::new();
        stoploss_order_types.insert("limit".to_string(), "limit".to_string());
        
        Self {
            stoploss_on_exchange: true,
            stoploss_order_types,
            ohlcv_candle_limit: 500,
            trades_has_history: true,
            ws_enabled: true,
            ..Default::default()
        }
    }
    
    /// Get OKX-specific features
    pub fn okx() -> Self {
        let mut stoploss_order_types = HashMap::new();
        stoploss_order_types.insert("limit".to_string(), "limit".to_string());
        
        Self {
            ohlcv_candle_limit: 100, // OKX special limit
            stoploss_on_exchange: true,
            stoploss_order_types,
            stoploss_query_requires_stop_flag: true,
            trades_has_history: false, // OKX doesn't support "since" parameter
            ws_enabled: true,
            ..Default::default()
        }
    }
    
    /// Get Bybit-specific features
    pub fn bybit() -> Self {
        let mut stoploss_order_types = HashMap::new();
        stoploss_order_types.insert("limit".to_string(), "limit".to_string());
        stoploss_order_types.insert("market".to_string(), "market".to_string());
        
        Self {
            stoploss_on_exchange: true,
            stoploss_order_types,
            ohlcv_candle_limit: 1000,
            trades_has_history: true,
            ws_enabled: true,
            ..Default::default()
        }
    }
    
    /// Get features for exchange by name
    pub fn for_exchange(name: &str) -> Self {
        match name.to_lowercase().as_str() {
            "binance" => Self::binance(),
            "bitget" => Self::bitget(),
            "okx" => Self::okx(),
            "bybit" => Self::bybit(),
            _ => Self::default(),
        }
    }
}

/// Validator for exchange-specific configurations
pub struct ExchangeValidator {
    features: ExchangeFeatures,
    exchange_name: String,
}

impl ExchangeValidator {
    pub fn new(exchange_name: &str) -> Self {
        Self {
            features: ExchangeFeatures::for_exchange(exchange_name),
            exchange_name: exchange_name.to_string(),
        }
    }
    
    /// Validate timeframe is supported
    pub fn validate_timeframe(&self, timeframe: &str) -> Result<()> {
        // Check if timeframe is in valid format
        if timeframe.is_empty() {
            return Err(ZuoyouError::Configuration(
                "Timeframe cannot be empty".to_string()
            ));
        }
        
        // Check if timeframe < 1m (not supported)
        let minutes = self.parse_timeframe_minutes(timeframe)?;
        if minutes < 1 {
            return Err(ZuoyouError::Configuration(
                "Timeframes < 1m are currently not supported".to_string()
            ));
        }
        
        Ok(())
    }
    
    /// Validate order types are supported
    pub fn validate_ordertypes(&self, order_types: &HashMap<String, String>) -> Result<()> {
        // Check if market orders are supported
        if order_types.values().any(|v| v == "market") {
            if !self.features.exchange_has_overrides.get("createMarketOrder").copied().unwrap_or(true) {
                return Err(ZuoyouError::Configuration(
                    format!("Exchange {} does not support market orders", self.exchange_name)
                ));
            }
        }
        
        // Check stoploss order types
        self.validate_stop_ordertypes(order_types)?;
        
        Ok(())
    }
    
    /// Validate stoploss order types
    pub fn validate_stop_ordertypes(&self, order_types: &HashMap<String, String>) -> Result<()> {
        if order_types.get("stoploss_on_exchange") == Some(&"true".to_string()) {
            if !self.features.stoploss_on_exchange {
                return Err(ZuoyouError::Configuration(
                    format!("On exchange stoploss is not supported for {}", self.exchange_name)
                ));
            }
        }
        
        Ok(())
    }
    
    /// Validate order time in force policies
    pub fn validate_order_time_in_force(&self, time_in_force: &HashMap<String, String>) -> Result<()> {
        for (key, value) in time_in_force {
            if !self.features.order_time_in_force.contains(&value.to_uppercase()) {
                return Err(ZuoyouError::Configuration(
                    format!(
                        "Time in force policy '{}' for '{}' is not supported for {}. Supported: {:?}",
                        value, key, self.exchange_name, self.features.order_time_in_force
                    )
                ));
            }
        }
        
        Ok(())
    }
    
    /// Validate pricing configuration
    pub fn validate_pricing(&self, use_order_book: bool) -> Result<()> {
        if use_order_book {
            if !self.features.exchange_has_overrides.get("fetchL2OrderBook").copied().unwrap_or(true) {
                return Err(ZuoyouError::Configuration(
                    format!("Orderbook not available for {}", self.exchange_name)
                ));
            }
        } else {
            if !self.features.tickers_have_price {
                return Err(ZuoyouError::Configuration(
                    format!("Ticker pricing not available for {}", self.exchange_name)
                ));
            }
        }
        
        Ok(())
    }
    
    /// Validate trade data availability
    pub fn validate_orderflow(&self, use_public_trades: bool) -> Result<()> {
        if use_public_trades && !self.features.trades_has_history {
            return Err(ZuoyouError::Configuration(
                format!("Trade data not available for {}. Can't use orderflow feature.", self.exchange_name)
            ));
        }
        
        Ok(())
    }
    
    /// Validate required startup candles don't exceed limits
    pub fn validate_startup_candles(&self, startup_candles: usize, _timeframe: &str) -> Result<()> {
        let candle_limit = self.features.ohlcv_candle_limit;
        let candle_count = startup_candles + 1; // +1 for current candle
        
        // Allow up to 5 API calls per pair
        let max_allowed = candle_limit * 5;
        
        if candle_count > max_allowed {
            warn!(
                "Startup candles ({}) may require many API calls for {}",
                startup_candles, self.exchange_name
            );
        }
        
        Ok(())
    }
    
    /// Get OHLCV candle limit for this exchange
    pub fn ohlcv_candle_limit(&self) -> usize {
        self.features.ohlcv_candle_limit
    }
    
    /// Check if exchange supports WebSocket
    pub fn ws_enabled(&self) -> bool {
        self.features.ws_enabled
    }
    
    /// Check if exchange supports stoploss on exchange
    pub fn stoploss_on_exchange(&self) -> bool {
        self.features.stoploss_on_exchange
    }
    
    /// Get exchange features
    pub fn features(&self) -> &ExchangeFeatures {
        &self.features
    }
    
    /// Parse timeframe string to minutes
    fn parse_timeframe_minutes(&self, timeframe: &str) -> Result<u64> {
        let tf = timeframe.to_lowercase();
        
        if tf.ends_with('m') {
            Ok(tf.trim_end_matches('m').parse::<u64>().unwrap_or(1))
        } else if tf.ends_with('h') {
            Ok(tf.trim_end_matches('h').parse::<u64>().unwrap_or(1) * 60)
        } else if tf.ends_with('d') {
            Ok(tf.trim_end_matches('d').parse::<u64>().unwrap_or(1) * 1440)
        } else if tf.ends_with('w') {
            Ok(tf.trim_end_matches('w').parse::<u64>().unwrap_or(1) * 10080)
        } else {
            Ok(timeframe.parse::<u64>().unwrap_or(1))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_binance_features() {
        let features = ExchangeFeatures::binance();
        assert!(features.stoploss_on_exchange);
        assert_eq!(features.ohlcv_candle_limit, 1000);
        assert!(features.trades_has_history);
    }
    
    #[test]
    fn test_okx_features() {
        let features = ExchangeFeatures::okx();
        assert_eq!(features.ohlcv_candle_limit, 100);
        assert!(!features.trades_has_history);
    }
    
    #[test]
    fn test_validate_timeframe() {
        let validator = ExchangeValidator::new("binance");
        assert!(validator.validate_timeframe("5m").is_ok());
        assert!(validator.validate_timeframe("1h").is_ok());
        assert!(validator.validate_timeframe("30s").is_err());
    }
    
    #[test]
    fn test_validate_order_time_in_force() {
        let validator = ExchangeValidator::new("binance");
        let mut tif = HashMap::new();
        tif.insert("entry".to_string(), "GTC".to_string());
        assert!(validator.validate_order_time_in_force(&tif).is_ok());
        
        tif.insert("entry".to_string(), "INVALID".to_string());
        assert!(validator.validate_order_time_in_force(&tif).is_err());
    }
}
