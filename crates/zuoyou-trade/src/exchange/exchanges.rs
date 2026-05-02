/// Phase 8: Exchange-specific Implementations
/// Binance, Bybit, OKX exchange-specific configurations and behaviors

use crate::config::ExchangeConfig;
use crate::errors::Result;
use crate::exchange::ccxt_adapter::CcxtAdapter;
use crate::exchange::types::Market;
use rust_decimal::Decimal;
use tracing::{info, debug};

// =========================================================================
// Binance Exchange
// =========================================================================

/// Binance-specific exchange implementation
pub struct BinanceExchange {
    base: CcxtAdapter,
    config: ExchangeConfig,
}

impl BinanceExchange {
    pub fn new(config: ExchangeConfig) -> Result<Self> {
        info!("Initializing Binance exchange...");
        let base = CcxtAdapter::from_name(config.clone())?;
        Ok(Self { base, config })
    }

    /// Get Binance-specific order types
    pub fn get_order_types(&self) -> Vec<String> {
        vec![
            "limit".to_string(),
            "market".to_string(),
            "stop_loss_limit".to_string(),
            "take_profit_limit".to_string(),
            "stop".to_string(),
            "take_profit".to_string(),
        ]
    }

    /// Get Binance-specific timeframes
    pub fn get_timeframes(&self) -> Vec<String> {
        vec![
            "1m".to_string(), "3m".to_string(), "5m".to_string(), "15m".to_string(),
            "30m".to_string(), "1h".to_string(), "2h".to_string(), "4h".to_string(),
            "6h".to_string(), "8h".to_string(), "12h".to_string(), "1d".to_string(),
            "3d".to_string(), "1w".to_string(), "1M".to_string(),
        ]
    }

    /// Check if a pair is valid on Binance
    pub fn is_valid_pair(&self, pair: &str) -> bool {
        // Binance pairs must be in format BASE/QUOTE
        pair.contains('/') && pair.split('/').count() == 2
    }

    /// Get minimum order sizes for Binance
    pub fn get_min_order_sizes(&self, market: &Market) -> Option<(Decimal, Decimal)> {
        // (min_amount, min_cost)
        if let (Some(amount_limits), Some(cost_limits)) =
            (&market.limits.amount, &market.limits.cost)
        {
            let min_amount = amount_limits.min.unwrap_or(Decimal::ZERO);
            let min_cost = cost_limits.min.unwrap_or(Decimal::ZERO);
            Some((min_amount, min_cost))
        } else {
            None
        }
    }

    /// Get Binance API rate limits
    pub fn get_rate_limits(&self) -> BinanceRateLimits {
        BinanceRateLimits {
            requests_per_second: 10,
            requests_per_minute: 1200,
            weight_per_minute: 6000,
        }
    }

    /// Get base reference for CCXT operations
    pub fn base(&self) -> &CcxtAdapter {
        &self.base
    }

    /// Get mutable base reference
    pub fn base_mut(&mut self) -> &mut CcxtAdapter {
        &mut self.base
    }
}

/// Binance API rate limits
#[derive(Debug, Clone)]
pub struct BinanceRateLimits {
    pub requests_per_second: u32,
    pub requests_per_minute: u32,
    pub weight_per_minute: u32,
}

// =========================================================================
// Bybit Exchange
// =========================================================================

/// Bybit-specific exchange implementation
pub struct BybitExchange {
    base: CcxtAdapter,
    config: ExchangeConfig,
}

impl BybitExchange {
    pub fn new(config: ExchangeConfig) -> Result<Self> {
        info!("Initializing Bybit exchange...");
        let base = CcxtAdapter::from_name(config.clone())?;
        Ok(Self { base, config })
    }

    /// Get Bybit-specific order types
    pub fn get_order_types(&self) -> Vec<String> {
        vec![
            "limit".to_string(),
            "market".to_string(),
            "stop_limit".to_string(),
            "stop_market".to_string(),
            "take_profit_limit".to_string(),
            "take_profit_market".to_string(),
        ]
    }

    /// Get Bybit-specific timeframes
    pub fn get_timeframes(&self) -> Vec<String> {
        vec![
            "1m".to_string(), "3m".to_string(), "5m".to_string(), "15m".to_string(),
            "30m".to_string(), "1h".to_string(), "2h".to_string(), "4h".to_string(),
            "6h".to_string(), "12h".to_string(), "1d".to_string(), "1w".to_string(),
            "1M".to_string(),
        ]
    }

    /// Get Bybit position mode (one-way or hedge mode)
    pub fn get_position_mode(&self) -> BybitPositionMode {
        BybitPositionMode::OneWay // Default to one-way mode
    }

    /// Get Bybit-specific leverage tiers
    pub fn get_leverage_tiers(&self, pair: &str) -> Vec<BybitLeverageTier> {
        // Bybit typically offers up to 100x leverage on major pairs
        if pair.contains("BTC") || pair.contains("ETH") {
            vec![
                BybitLeverageTier { min_value: Decimal::ZERO, max_value: Decimal::from(50000), leverage: 100 },
                BybitLeverageTier { min_value: Decimal::from(50000), max_value: Decimal::from(100000), leverage: 50 },
                BybitLeverageTier { min_value: Decimal::from(100000), max_value: Decimal::from(500000), leverage: 25 },
                BybitLeverageTier { min_value: Decimal::from(500000), max_value: Decimal::from(1000000), leverage: 10 },
                BybitLeverageTier { min_value: Decimal::from(1000000), max_value: Decimal::MAX, leverage: 5 },
            ]
        } else {
            vec![
                BybitLeverageTier { min_value: Decimal::ZERO, max_value: Decimal::from(10000), leverage: 50 },
                BybitLeverageTier { min_value: Decimal::from(10000), max_value: Decimal::from(50000), leverage: 25 },
                BybitLeverageTier { min_value: Decimal::from(50000), max_value: Decimal::from(250000), leverage: 10 },
                BybitLeverageTier { min_value: Decimal::from(250000), max_value: Decimal::MAX, leverage: 5 },
            ]
        }
    }

    /// Get Bybit API rate limits
    pub fn get_rate_limits(&self) -> BybitRateLimits {
        BybitRateLimits {
            requests_per_second: 50,
            requests_per_minute: 120,
        }
    }

    /// Get base reference for CCXT operations
    pub fn base(&self) -> &CcxtAdapter {
        &self.base
    }

    /// Get mutable base reference
    pub fn base_mut(&mut self) -> &mut CcxtAdapter {
        &mut self.base
    }
}

/// Bybit position mode
#[derive(Debug, Clone, PartialEq)]
pub enum BybitPositionMode {
    /// One-way position mode (single position per symbol)
    OneWay,
    /// Hedge mode (long and short positions simultaneously)
    Hedge,
}

/// Bybit leverage tier
#[derive(Debug, Clone)]
pub struct BybitLeverageTier {
    pub min_value: Decimal,
    pub max_value: Decimal,
    pub leverage: u32,
}

/// Bybit API rate limits
#[derive(Debug, Clone)]
pub struct BybitRateLimits {
    pub requests_per_second: u32,
    pub requests_per_minute: u32,
}

// =========================================================================
// OKX Exchange
// =========================================================================

/// OKX-specific exchange implementation
pub struct OKXExchange {
    base: CcxtAdapter,
    config: ExchangeConfig,
}

impl OKXExchange {
    pub fn new(config: ExchangeConfig) -> Result<Self> {
        info!("Initializing OKX exchange...");
        let base = CcxtAdapter::from_name(config.clone())?;
        Ok(Self { base, config })
    }

    /// Get OKX-specific order types
    pub fn get_order_types(&self) -> Vec<String> {
        vec![
            "limit".to_string(),
            "market".to_string(),
            "stop_limit".to_string(),
            "stop_market".to_string(),
            "trigger_limit".to_string(),
            "trigger_market".to_string(),
            "post_only".to_string(),
            "fok".to_string(),
            "ioc".to_string(),
        ]
    }

    /// Get OKX-specific timeframes
    pub fn get_timeframes(&self) -> Vec<String> {
        vec![
            "1m".to_string(), "3m".to_string(), "5m".to_string(), "15m".to_string(),
            "30m".to_string(), "1H".to_string(), "2H".to_string(), "4H".to_string(),
            "6H".to_string(), "12H".to_string(), "1D".to_string(), "1W".to_string(),
            "1M".to_string(), "3M".to_string(),
        ]
    }

    /// Get OKX instrument type
    pub fn get_instrument_type(&self, pair: &str) -> OKXInstrumentType {
        if pair.contains("-SWAP") {
            OKXInstrumentType::Swap
        } else if pair.contains("-FUTURES") {
            OKXInstrumentType::Futures
        } else {
            OKXInstrumentType::Spot
        }
    }

    /// Get OKX account mode
    pub fn get_account_mode(&self) -> OKXAccountMode {
        OKXAccountMode::Cross // Default to cross margin mode
    }

    /// Get OKX API rate limits
    pub fn get_rate_limits(&self) -> OKXRateLimits {
        OKXRateLimits {
            requests_per_second: 20,
            requests_per_minute: 600,
        }
    }

    /// Get base reference for CCXT operations
    pub fn base(&self) -> &CcxtAdapter {
        &self.base
    }

    /// Get mutable base reference
    pub fn base_mut(&mut self) -> &mut CcxtAdapter {
        &mut self.base
    }
}

/// OKX instrument type
#[derive(Debug, Clone, PartialEq)]
pub enum OKXInstrumentType {
    Spot,
    Swap,
    Futures,
    Option,
}

/// OKX account mode
#[derive(Debug, Clone, PartialEq)]
pub enum OKXAccountMode {
    /// Simple account mode
    Simple,
    /// Single-currency margin mode
    SingleCurrencyMargin,
    /// Multi-currency margin mode
    MultiCurrencyMargin,
    /// Portfolio margin mode
    PortfolioMargin,
    /// Cross margin mode
    Cross,
}

/// OKX API rate limits
#[derive(Debug, Clone)]
pub struct OKXRateLimits {
    pub requests_per_second: u32,
    pub requests_per_minute: u32,
}

// =========================================================================
// Exchange Factory
// =========================================================================

/// Exchange factory - creates exchange-specific instances
pub struct ExchangeFactory;

impl ExchangeFactory {
    /// Create an exchange-specific instance based on the exchange name
    pub fn create(config: &ExchangeConfig) -> Result<ExchangeType> {
        match config.name.to_lowercase().as_str() {
            "binance" => {
                Ok(ExchangeType::Binance(BinanceExchange::new(config.clone())?))
            }
            "bybit" => {
                Ok(ExchangeType::Bybit(BybitExchange::new(config.clone())?))
            }
            "okx" | "okex" => {
                Ok(ExchangeType::OKX(OKXExchange::new(config.clone())?))
            }
            _ => {
                // For other exchanges, use the generic CCXT adapter
                Ok(ExchangeType::Generic(CcxtAdapter::from_name(config.clone())?))
            }
        }
    }

    /// Get common timeframes for an exchange
    pub fn get_timeframes(exchange_name: &str) -> Vec<String> {
        match exchange_name.to_lowercase().as_str() {
            "binance" => BinanceExchange::get_timeframes_for_static(),
            "bybit" => BybitExchange::get_timeframes_for_static(),
            "okx" | "okex" => OKXExchange::get_timeframes_for_static(),
            _ => vec![
                "1m".to_string(), "5m".to_string(), "15m".to_string(), "30m".to_string(),
                "1h".to_string(), "4h".to_string(), "1d".to_string(), "1w".to_string(),
            ],
        }
    }

    /// Get exchange features
    pub fn get_features(exchange_name: &str) -> ExchangeFeatureInfo {
        match exchange_name.to_lowercase().as_str() {
            "binance" => ExchangeFeatureInfo {
                name: "Binance".to_string(),
                supports_spot: true,
                supports_futures: true,
                supports_margin: true,
                supports_stoploss: true,
                supports_websocket: true,
                max_leverage: 125,
                api_rate_limit: "10 req/s, 1200 req/min".to_string(),
            },
            "bybit" => ExchangeFeatureInfo {
                name: "Bybit".to_string(),
                supports_spot: true,
                supports_futures: true,
                supports_margin: false,
                supports_stoploss: true,
                supports_websocket: true,
                max_leverage: 100,
                api_rate_limit: "50 req/s, 120 req/min".to_string(),
            },
            "okx" | "okex" => ExchangeFeatureInfo {
                name: "OKX".to_string(),
                supports_spot: true,
                supports_futures: true,
                supports_margin: true,
                supports_stoploss: true,
                supports_websocket: true,
                max_leverage: 125,
                api_rate_limit: "20 req/s, 600 req/min".to_string(),
            },
            _ => ExchangeFeatureInfo {
                name: exchange_name.to_string(),
                supports_spot: true,
                supports_futures: false,
                supports_margin: false,
                supports_stoploss: false,
                supports_websocket: false,
                max_leverage: 1,
                api_rate_limit: "Unknown".to_string(),
            },
        }
    }
}

/// Exchange type enum
pub enum ExchangeType {
    Binance(BinanceExchange),
    Bybit(BybitExchange),
    OKX(OKXExchange),
    Generic(CcxtAdapter),
}

/// Exchange feature information
#[derive(Debug, Clone)]
pub struct ExchangeFeatureInfo {
    pub name: String,
    pub supports_spot: bool,
    pub supports_futures: bool,
    pub supports_margin: bool,
    pub supports_stoploss: bool,
    pub supports_websocket: bool,
    pub max_leverage: u32,
    pub api_rate_limit: String,
}

// Static helper methods for the factory
impl BinanceExchange {
    fn get_timeframes_for_static() -> Vec<String> {
        vec![
            "1m".to_string(), "3m".to_string(), "5m".to_string(), "15m".to_string(),
            "30m".to_string(), "1h".to_string(), "2h".to_string(), "4h".to_string(),
            "6h".to_string(), "8h".to_string(), "12h".to_string(), "1d".to_string(),
            "3d".to_string(), "1w".to_string(), "1M".to_string(),
        ]
    }
}

impl BybitExchange {
    fn get_timeframes_for_static() -> Vec<String> {
        vec![
            "1m".to_string(), "3m".to_string(), "5m".to_string(), "15m".to_string(),
            "30m".to_string(), "1h".to_string(), "2h".to_string(), "4h".to_string(),
            "6h".to_string(), "12h".to_string(), "1d".to_string(), "1w".to_string(),
            "1M".to_string(),
        ]
    }
}

impl OKXExchange {
    fn get_timeframes_for_static() -> Vec<String> {
        vec![
            "1m".to_string(), "3m".to_string(), "5m".to_string(), "15m".to_string(),
            "30m".to_string(), "1H".to_string(), "2H".to_string(), "4H".to_string(),
            "6H".to_string(), "12H".to_string(), "1D".to_string(), "1W".to_string(),
            "1M".to_string(), "3M".to_string(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_binance_order_types() {
        let config = ExchangeConfig {
            name: "binance".to_string(),
            key: None,
            secret: None,
            password: None,
            sandbox: true,
            ccxt_rate_limit: true,
            ccxt_config: Default::default(),
            ccxt_sync_config: Default::default(),
            ccxt_async_config: Default::default(),
            pair_whitelist: vec!["BTC/USDT".to_string()],
            pair_blacklist: vec![],
        };

        let exchange = BinanceExchange::new(config).unwrap();
        let order_types = exchange.get_order_types();
        assert!(order_types.contains(&"limit".to_string()));
        assert!(order_types.contains(&"market".to_string()));
        assert!(order_types.contains(&"stop_loss_limit".to_string()));
    }

    #[test]
    #[ignore] // Requires network access to Bybit API
    fn test_bybit_leverage_tiers() {
        let config = ExchangeConfig {
            name: "bybit".to_string(),
            key: None,
            secret: None,
            password: None,
            sandbox: true,
            ccxt_rate_limit: true,
            ccxt_config: Default::default(),
            ccxt_sync_config: Default::default(),
            ccxt_async_config: Default::default(),
            pair_whitelist: vec!["BTC/USDT".to_string()],
            pair_blacklist: vec![],
        };

        let exchange = BybitExchange::new(config).unwrap();
        let tiers = exchange.get_leverage_tiers("BTC/USDT");
        assert!(!tiers.is_empty());
        assert_eq!(tiers[0].leverage, 100);
    }

    #[test]
    fn test_exchange_factory() {
        let config = ExchangeConfig {
            name: "binance".to_string(),
            key: None,
            secret: None,
            password: None,
            sandbox: true,
            ccxt_rate_limit: true,
            ccxt_config: Default::default(),
            ccxt_sync_config: Default::default(),
            ccxt_async_config: Default::default(),
            pair_whitelist: vec!["BTC/USDT".to_string()],
            pair_blacklist: vec![],
        };

        let exchange = ExchangeFactory::create(&config).unwrap();
        match exchange {
            ExchangeType::Binance(_) => {},
            _ => panic!("Expected Binance exchange"),
        }
    }

    #[test]
    fn test_exchange_features() {
        let binance_features = ExchangeFactory::get_features("binance");
        assert!(binance_features.supports_spot);
        assert!(binance_features.supports_futures);
        assert_eq!(binance_features.max_leverage, 125);

        let bybit_features = ExchangeFactory::get_features("bybit");
        assert_eq!(bybit_features.max_leverage, 100);
    }
}
