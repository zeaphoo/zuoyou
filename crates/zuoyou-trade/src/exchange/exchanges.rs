/// Phase 8: Exchange-specific Implementations
/// Binance, Bybit, OKX exchange-specific configurations and behaviors

use crate::config::ExchangeConfig;
use crate::errors::{Result, ZuoyouError};
use crate::exchange::ccxt_adapter::CcxtAdapter;
use crate::exchange::interface::FundingRateHistory;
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
        pair.contains('/') && pair.split('/').count() == 2
    }

    /// Get minimum order sizes for Binance
    pub fn get_min_order_sizes(&self, market: &Market) -> Option<(Decimal, Decimal)> {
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

    pub fn base(&self) -> &CcxtAdapter {
        &self.base
    }

    pub fn base_mut(&mut self) -> &mut CcxtAdapter {
        &mut self.base
    }

    // -----------------------------------------------------------------------
    // Futures: Funding Rate History (ccxt-rust Funding trait)
    // -----------------------------------------------------------------------

    /// Fetch funding rate history for a futures symbol.
    ///
    /// Bypasses the generic `CcxtAdapter` and directly uses ccxt-rust's
    /// `Funding` trait, which is not exposed through the main `Exchange`
    /// trait object.
    pub async fn fetch_funding_rate_history(
        &self,
        symbol: &str,
        since: Option<i64>,
        limit: Option<usize>,
    ) -> Result<Vec<FundingRateHistory>> {
        use ccxt_rust::traits::funding::Funding;

        let binance = Self::create_binance(&self.config)?;
        let ccxt_limit = limit.map(|l| l as u32);

        let history = binance
            .fetch_funding_rate_history(symbol, since, ccxt_limit)
            .await
            .map_err(|e| {
                ZuoyouError::Exchange(format!("Binance fetch_funding_rate_history: {}", e))
            })?;

        Ok(history
            .into_iter()
            .filter_map(|item| {
                let funding_rate = item.funding_rate?;
                let timestamp = item.timestamp?;
                let datetime = item
                    .datetime
                    .clone()
                    .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
                    .map(|dt| dt.with_timezone(&chrono::Utc))
                    .unwrap_or_else(|| chrono::Utc::now());

                Some(FundingRateHistory {
                    symbol: item.symbol,
                    funding_rate,
                    timestamp,
                    datetime,
                })
            })
            .collect())
    }

    fn create_binance(config: &ExchangeConfig) -> Result<ccxt_rust::Binance> {
        let api_key = config.key.as_deref().unwrap_or("");
        let secret = config.secret.as_deref().unwrap_or("");
        let sandbox = config.sandbox;

        let mut b = ccxt_rust::Binance::builder().sandbox(sandbox);
        if !api_key.is_empty() {
            b = b.api_key(api_key);
        }
        if !secret.is_empty() {
            b = b.secret(secret);
        }
        b.build()
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to create Binance: {}", e)))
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

    pub fn get_timeframes(&self) -> Vec<String> {
        vec![
            "1m".to_string(), "3m".to_string(), "5m".to_string(), "15m".to_string(),
            "30m".to_string(), "1h".to_string(), "2h".to_string(), "4h".to_string(),
            "6h".to_string(), "12h".to_string(), "1d".to_string(), "1w".to_string(),
            "1M".to_string(),
        ]
    }

    pub fn get_position_mode(&self) -> BybitPositionMode {
        BybitPositionMode::OneWay
    }

    pub fn get_leverage_tiers(&self, pair: &str) -> Vec<BybitLeverageTier> {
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

    pub fn get_rate_limits(&self) -> BybitRateLimits {
        BybitRateLimits {
            requests_per_second: 50,
            requests_per_minute: 120,
        }
    }

    pub fn base(&self) -> &CcxtAdapter {
        &self.base
    }

    pub fn base_mut(&mut self) -> &mut CcxtAdapter {
        &mut self.base
    }

    // -----------------------------------------------------------------------
    // Futures: Funding Rate History
    // -----------------------------------------------------------------------

    pub async fn fetch_funding_rate_history(
        &self,
        symbol: &str,
        since: Option<i64>,
        limit: Option<usize>,
    ) -> Result<Vec<FundingRateHistory>> {
        use ccxt_rust::traits::funding::Funding;

        let bybit = Self::create_bybit(&self.config)?;
        let ccxt_limit = limit.map(|l| l as u32);

        let history = bybit
            .fetch_funding_rate_history(symbol, since, ccxt_limit)
            .await
            .map_err(|e| {
                ZuoyouError::Exchange(format!("Bybit fetch_funding_rate_history: {}", e))
            })?;

        Ok(history
            .into_iter()
            .filter_map(|item| {
                let funding_rate = item.funding_rate?;
                let timestamp = item.timestamp?;
                let datetime = item
                    .datetime
                    .clone()
                    .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
                    .map(|dt| dt.with_timezone(&chrono::Utc))
                    .unwrap_or_else(|| chrono::Utc::now());

                Some(FundingRateHistory {
                    symbol: item.symbol,
                    funding_rate,
                    timestamp,
                    datetime,
                })
            })
            .collect())
    }

    fn create_bybit(config: &ExchangeConfig) -> Result<ccxt_rust::Bybit> {
        let api_key = config.key.as_deref().unwrap_or("");
        let secret = config.secret.as_deref().unwrap_or("");
        let sandbox = config.sandbox;

        let mut b = ccxt_rust::Bybit::builder().sandbox(sandbox);
        if !api_key.is_empty() {
            b = b.api_key(api_key);
        }
        if !secret.is_empty() {
            b = b.secret(secret);
        }
        b.build()
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to create Bybit: {}", e)))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum BybitPositionMode {
    OneWay,
    Hedge,
}

#[derive(Debug, Clone)]
pub struct BybitLeverageTier {
    pub min_value: Decimal,
    pub max_value: Decimal,
    pub leverage: u32,
}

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

    pub fn get_timeframes(&self) -> Vec<String> {
        vec![
            "1m".to_string(), "3m".to_string(), "5m".to_string(), "15m".to_string(),
            "30m".to_string(), "1H".to_string(), "2H".to_string(), "4H".to_string(),
            "6H".to_string(), "12H".to_string(), "1D".to_string(), "1W".to_string(),
            "1M".to_string(), "3M".to_string(),
        ]
    }

    pub fn get_instrument_type(&self, pair: &str) -> OKXInstrumentType {
        if pair.contains("-SWAP") {
            OKXInstrumentType::Swap
        } else if pair.contains("-FUTURES") {
            OKXInstrumentType::Futures
        } else {
            OKXInstrumentType::Spot
        }
    }

    pub fn get_account_mode(&self) -> OKXAccountMode {
        OKXAccountMode::Cross
    }

    pub fn get_rate_limits(&self) -> OKXRateLimits {
        OKXRateLimits {
            requests_per_second: 20,
            requests_per_minute: 600,
        }
    }

    pub fn base(&self) -> &CcxtAdapter {
        &self.base
    }

    pub fn base_mut(&mut self) -> &mut CcxtAdapter {
        &mut self.base
    }

    // -----------------------------------------------------------------------
    // Futures: Funding Rate History
    // -----------------------------------------------------------------------

    pub async fn fetch_funding_rate_history(
        &self,
        symbol: &str,
        since: Option<i64>,
        limit: Option<usize>,
    ) -> Result<Vec<FundingRateHistory>> {
        use ccxt_rust::traits::funding::Funding;

        let okx = Self::create_okx(&self.config)?;
        let ccxt_limit = limit.map(|l| l as u32);

        let history = okx
            .fetch_funding_rate_history(symbol, since, ccxt_limit)
            .await
            .map_err(|e| {
                ZuoyouError::Exchange(format!("OKX fetch_funding_rate_history: {}", e))
            })?;

        Ok(history
            .into_iter()
            .filter_map(|item| {
                let funding_rate = item.funding_rate?;
                let timestamp = item.timestamp?;
                let datetime = item
                    .datetime
                    .clone()
                    .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
                    .map(|dt| dt.with_timezone(&chrono::Utc))
                    .unwrap_or_else(|| chrono::Utc::now());

                Some(FundingRateHistory {
                    symbol: item.symbol,
                    funding_rate,
                    timestamp,
                    datetime,
                })
            })
            .collect())
    }

    fn create_okx(config: &ExchangeConfig) -> Result<ccxt_rust::Okx> {
        let api_key = config.key.as_deref().unwrap_or("");
        let secret = config.secret.as_deref().unwrap_or("");
        let password = config.password.as_deref().unwrap_or("");
        let sandbox = config.sandbox;

        let mut b = ccxt_rust::Okx::builder().sandbox(sandbox);
        if !api_key.is_empty() {
            b = b.api_key(api_key);
        }
        if !secret.is_empty() {
            b = b.secret(secret);
        }
        if !password.is_empty() {
            b = b.password(password);
        }
        b.build()
            .map_err(|e| ZuoyouError::Exchange(format!("Failed to create OKX: {}", e)))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum OKXInstrumentType {
    Spot,
    Swap,
    Futures,
    Option,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OKXAccountMode {
    Simple,
    SingleCurrencyMargin,
    MultiCurrencyMargin,
    PortfolioMargin,
    Cross,
}

#[derive(Debug, Clone)]
pub struct OKXRateLimits {
    pub requests_per_second: u32,
    pub requests_per_minute: u32,
}

// =========================================================================
// Exchange Factory
// =========================================================================

pub struct ExchangeFactory;

impl ExchangeFactory {
    pub fn create(config: &ExchangeConfig) -> Result<ExchangeType> {
        match config.name.to_lowercase().as_str() {
            "binance" => Ok(ExchangeType::Binance(BinanceExchange::new(config.clone())?)),
            "bybit" => Ok(ExchangeType::Bybit(BybitExchange::new(config.clone())?)),
            "okx" | "okex" => Ok(ExchangeType::OKX(OKXExchange::new(config.clone())?)),
            _ => Ok(ExchangeType::Generic(CcxtAdapter::from_name(config.clone())?)),
        }
    }

    pub fn get_timeframes(exchange_name: &str) -> Vec<String> {
        match exchange_name.to_lowercase().as_str() {
            "binance" => BinanceExchange::get_timeframes_static(),
            "bybit" => BybitExchange::get_timeframes_static(),
            "okx" | "okex" => OKXExchange::get_timeframes_static(),
            _ => vec![
                "1m".to_string(), "5m".to_string(), "15m".to_string(), "30m".to_string(),
                "1h".to_string(), "4h".to_string(), "1d".to_string(), "1w".to_string(),
            ],
        }
    }

    pub fn get_features(exchange_name: &str) -> ExchangeFeatureInfo {
        match exchange_name.to_lowercase().as_str() {
            "binance" => ExchangeFeatureInfo {
                name: "Binance".to_string(),
                supports_spot: true,
                supports_futures: true,
                supports_margin: true,
                supports_stoploss: true,
                supports_websocket: true,
                supports_funding_rate: true,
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
                supports_funding_rate: true,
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
                supports_funding_rate: true,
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
                supports_funding_rate: false,
                max_leverage: 1,
                api_rate_limit: "Unknown".to_string(),
            },
        }
    }
}

pub enum ExchangeType {
    Binance(BinanceExchange),
    Bybit(BybitExchange),
    OKX(OKXExchange),
    Generic(CcxtAdapter),
}

#[derive(Debug, Clone)]
pub struct ExchangeFeatureInfo {
    pub name: String,
    pub supports_spot: bool,
    pub supports_futures: bool,
    pub supports_margin: bool,
    pub supports_stoploss: bool,
    pub supports_websocket: bool,
    pub supports_funding_rate: bool,
    pub max_leverage: u32,
    pub api_rate_limit: String,
}

impl BinanceExchange {
    fn get_timeframes_static() -> Vec<String> {
        vec![
            "1m".to_string(), "3m".to_string(), "5m".to_string(), "15m".to_string(),
            "30m".to_string(), "1h".to_string(), "2h".to_string(), "4h".to_string(),
            "6h".to_string(), "8h".to_string(), "12h".to_string(), "1d".to_string(),
            "3d".to_string(), "1w".to_string(), "1M".to_string(),
        ]
    }
}

impl BybitExchange {
    fn get_timeframes_static() -> Vec<String> {
        vec![
            "1m".to_string(), "3m".to_string(), "5m".to_string(), "15m".to_string(),
            "30m".to_string(), "1h".to_string(), "2h".to_string(), "4h".to_string(),
            "6h".to_string(), "12h".to_string(), "1d".to_string(), "1w".to_string(),
            "1M".to_string(),
        ]
    }
}

impl OKXExchange {
    fn get_timeframes_static() -> Vec<String> {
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
        assert!(binance_features.supports_funding_rate);
        assert_eq!(binance_features.max_leverage, 125);
    }
}
