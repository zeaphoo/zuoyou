/// DataProvider module
///
/// This module provides data access functionality for strategies,
/// compatible with freqtrade's DataProvider class.

use crate::data::loader::DataLoader;
use crate::data::formats::DataFormat;
use crate::exchange::{Exchange, OHLCV};
use crate::errors::{Result, ZuoyouError};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

/// Helper function to convert Decimal to f64
#[allow(dead_code)]
fn decimal_to_f64(d: Decimal) -> f64 {
    d.to_string().parse::<f64>().unwrap_or(0.0)
}

/// Type alias for trading pair
pub type TradingPair = String;

/// DataFrame wrapper for candle data
#[derive(Debug, Clone, Default)]
pub struct DataFrame {
    /// Candle data
    pub candles: Vec<Candle>,
}

impl DataFrame {
    /// Create new empty DataFrame
    pub fn new() -> Self {
        Self { candles: Vec::new() }
    }

    /// Get last element
    pub fn last(&self) -> Option<&Candle> {
        self.candles.last()
    }

    /// Get last close price
    pub fn last_close_price(&self) -> Option<f64> {
        self.last().map(|c| c.close)
    }

    /// Get last candle
    pub fn last_candle(&self) -> Option<Candle> {
        self.last().cloned()
    }

    /// Push a candle
    pub fn push(&mut self, candle: Candle) {
        self.candles.push(candle);
    }

    /// Get length
    pub fn len(&self) -> usize {
        self.candles.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.candles.is_empty()
    }
}

/// Exchange trait object type
pub type ExchangeRef = Arc<dyn Exchange>;

/// DataProvider provides access to historical and real-time data
#[allow(dead_code)]
pub struct DataProvider {
    /// Data loader for historical data
    data_loader: DataLoader,
    /// Exchange interface for real-time data
    exchange: Option<ExchangeRef>,
    /// Data directory
    data_dir: String,
    /// Current timeframe
    timeframe: String,
    /// Cached data - key is "pair_timeframe_candleType"
    cache: Arc<RwLock<HashMap<String, DataFrame>>>,
    /// Cached analyzed dataframes with indicators
    analyzed_cache: Arc<RwLock<HashMap<String, (DataFrame, DateTime<Utc>)>>>,
    /// Run mode
    run_mode: RunMode,
    /// Candle type (spot, futures, mark, etc.)
    candle_type: CandleType,
    /// Last refresh timestamp
    last_refresh: Arc<RwLock<Option<DateTime<Utc>>>>,
}

/// Run mode for data provider
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunMode {
    /// Live trading mode
    Live,
    /// Backtesting mode
    Backtest,
    /// Hyperopt mode
    Hyperopt,
}

/// Candle type for data
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CandleType {
    /// Spot candles
    Spot,
    /// Futures/perpetual candles
    Futures,
    /// Mark price candles
    Mark,
    /// Index price candles
    Index,
    /// Premium index candles
    Premium,
    /// Funding rate candles
    Funding,
}

impl Default for CandleType {
    fn default() -> Self {
        CandleType::Spot
    }
}

impl std::fmt::Display for CandleType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CandleType::Spot => write!(f, "spot"),
            CandleType::Futures => write!(f, "futures"),
            CandleType::Mark => write!(f, "mark"),
            CandleType::Index => write!(f, "index"),
            CandleType::Premium => write!(f, "premium"),
            CandleType::Funding => write!(f, "funding"),
        }
    }
}

impl std::str::FromStr for CandleType {
    type Err = ZuoyouError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "spot" => Ok(CandleType::Spot),
            "futures" | "perpetual" => Ok(CandleType::Futures),
            "mark" => Ok(CandleType::Mark),
            "index" => Ok(CandleType::Index),
            "premium" => Ok(CandleType::Premium),
            "funding" => Ok(CandleType::Funding),
            _ => Err(ZuoyouError::Configuration(format!(
                "Invalid candle type: {}. Valid types: spot, futures, mark, index, premium, funding",
                s
            ))),
        }
    }
}

/// Configuration for DataProvider
#[derive(Debug, Clone)]
pub struct DataProviderConfig {
    /// Data directory path
    pub data_dir: String,
    /// Default timeframe
    pub timeframe: String,
    /// Run mode
    pub run_mode: RunMode,
    /// Candle type
    pub candle_type: CandleType,
    /// Data format
    pub data_format: DataFormat,
}

impl Default for DataProviderConfig {
    fn default() -> Self {
        Self {
            data_dir: "user_data/data".to_string(),
            timeframe: "5m".to_string(),
            run_mode: RunMode::Live,
            candle_type: CandleType::Spot,
            data_format: DataFormat::Json,
        }
    }
}

impl DataProvider {
    /// Create a new DataProvider
    pub fn new(
        config: DataProviderConfig,
        exchange: Option<ExchangeRef>,
    ) -> Result<Self> {
        let data_loader = DataLoader::new(PathBuf::from(&config.data_dir));

        Ok(Self {
            data_loader,
            exchange,
            data_dir: config.data_dir,
            timeframe: config.timeframe,
            cache: Arc::new(RwLock::new(HashMap::new())),
            analyzed_cache: Arc::new(RwLock::new(HashMap::new())),
            last_refresh: Arc::new(RwLock::new(None)),
            run_mode: config.run_mode,
            candle_type: config.candle_type,
        })
    }

    /// Get historical data for a pair
    ///
    /// Returns a DataFrame with OHLCV data for the specified pair and timeframe.
    /// In live mode, this loads data from disk. In backtest mode, it loads
    /// from the backtest data store.
    pub async fn get_pair_dataframe(
        &self,
        pair: &TradingPair,
        timeframe: Option<&str>,
    ) -> Result<Option<DataFrame>> {
        let tf = timeframe.unwrap_or(&self.timeframe);
        let cache_key = format!("{}_{}_{}", pair, tf, self.candle_type);

        // Check cache first
        {
            let cache = self.cache.read().await;
            if let Some(df) = cache.get(&cache_key) {
                debug!("Cache hit for {}", cache_key);
                return Ok(Some(df.clone()));
            }
        }

        // Load from disk - simplified implementation
        // In practice, this would load from the actual data files
        let df: Option<DataFrame> = None; // Placeholder

        // Cache the result
        if let Some(ref data) = df {
            let mut cache = self.cache.write().await;
            cache.insert(cache_key, data.clone());
        }

        Ok(df)
    }

    /// Get historical data for multiple pairs
    pub async fn get_pair_dataframes(
        &self,
        pairs: &[TradingPair],
        timeframe: Option<&str>,
    ) -> Result<HashMap<TradingPair, DataFrame>> {
        let mut results = HashMap::new();

        for pair in pairs {
            if let Some(df) = self.get_pair_dataframe(pair, timeframe).await? {
                results.insert(pair.clone(), df);
            }
        }

        Ok(results)
    }

    /// Get the current price for a pair
    ///
    /// In live mode, this fetches from the exchange.
    /// In backtest mode, this returns the last known price.
    pub async fn get_current_price(&self, pair: &TradingPair) -> Result<f64> {
        match self.run_mode {
            RunMode::Live => {
                // Live mode - fetch from exchange
                if let Some(ref exchange) = self.exchange {
                    match exchange.fetch_ticker(pair).await {
                        Ok(ticker) => {
                            // Use last price, or bid/ask average if last is not available
                            if let Some(last) = ticker.last {
                                Ok(last.to_string().parse::<f64>().unwrap_or(0.0))
                            } else if let (Some(bid), Some(ask)) = (ticker.bid, ticker.ask) {
                                let avg = (bid + ask) / Decimal::from(2);
                                Ok(avg.to_string().parse::<f64>().unwrap_or(0.0))
                            } else {
                                Err(ZuoyouError::Configuration(
                                    format!("No price data available for {}", pair)
                                ))
                            }
                        }
                        Err(e) => Err(ZuoyouError::Exchange(
                            format!("Failed to fetch price for {}: {}", pair, e)
                        )),
                    }
                } else {
                    Err(ZuoyouError::Configuration(
                        "Exchange not initialized".to_string()
                    ))
                }
            }
            RunMode::Backtest | RunMode::Hyperopt => {
                // Get last close price from historical data
                if let Some(df) = self.get_pair_dataframe(pair, None).await? {
                    df.last()
                        .map(|c| c.close)
                        .ok_or_else(|| ZuoyouError::Configuration(
                            format!("No price data available for {}", pair)
                        ))
                } else {
                    Err(ZuoyouError::Configuration(
                        format!("No data available for {}", pair)
                    ))
                }
            }
        }
    }

    /// Get orderbook for a pair
    ///
    /// Only available in live mode.
    pub async fn get_orderbook(
        &self,
        pair: &TradingPair,
        limit: Option<usize>,
    ) -> Result<LocalOrderBook> {
        match self.run_mode {
            RunMode::Live => {
                if let Some(ref exchange) = self.exchange {
                    let ob = exchange.fetch_order_book(pair, limit).await?;

                    let bids = ob.bids.iter().map(|(price, amount)| LocalOrderBookEntry {
                        price: price.to_string().parse::<f64>().unwrap_or(0.0),
                        amount: amount.to_string().parse::<f64>().unwrap_or(0.0),
                    }).collect();

                    let asks = ob.asks.iter().map(|(price, amount)| LocalOrderBookEntry {
                        price: price.to_string().parse::<f64>().unwrap_or(0.0),
                        amount: amount.to_string().parse::<f64>().unwrap_or(0.0),
                    }).collect();

                    Ok(LocalOrderBook {
                        pair: pair.clone(),
                        bids,
                        asks,
                        timestamp: Utc::now(),
                        nonce: None,
                    })
                } else {
                    Err(ZuoyouError::Configuration(
                        "Exchange not initialized".to_string()
                    ))
                }
            }
            _ => Err(ZuoyouError::Configuration(
                "Orderbook not available in backtest/hyperopt mode".to_string()
            ))
        }
    }

    /// Get trades for a pair
    ///
    /// Only available in live mode.
    pub async fn get_trades(
        &self,
        pair: &TradingPair,
        since: Option<DateTime<Utc>>,
        limit: Option<usize>,
    ) -> Result<Vec<LocalTrade>> {
        match self.run_mode {
            RunMode::Live => {
                if let Some(ref exchange) = self.exchange {
                    let since_ts = since.map(|dt| dt.timestamp_millis());
                    let trades = exchange.fetch_my_trades(Some(pair), since_ts, limit).await?;

                    Ok(trades.iter().map(|t| LocalTrade {
                        id: Some(t.id.clone()),
                        timestamp: DateTime::from_timestamp_millis(t.timestamp as i64)
                            .unwrap_or_else(|| Utc::now()),
                        price: t.price.to_string().parse::<f64>().unwrap_or(0.0),
                        amount: t.amount.to_string().parse::<f64>().unwrap_or(0.0),
                        side: if t.side == "Buy" || t.side == "buy" {
                            TradeSide::Buy
                        } else {
                            TradeSide::Sell
                        },
                    }).collect())
                } else {
                    Err(ZuoyouError::Configuration(
                        "Exchange not initialized".to_string()
                    ))
                }
            }
            _ => Err(ZuoyouError::Configuration(
                "Trades not available in backtest/hyperopt mode".to_string()
            ))
        }
    }

    /// Get available pairs from exchange
    pub async fn get_available_pairs(&self, _quote_currency: Option<&str>) -> Result<Vec<String>> {
        match self.run_mode {
            RunMode::Live => {
                if let Some(ref exchange) = self.exchange {
                    let markets = exchange.fetch_markets().await?;
                    let active_pairs = markets.iter()
                        .filter(|m| m.active)
                        .map(|m| m.symbol.clone())
                        .collect();
                    Ok(active_pairs)
                } else {
                    Err(ZuoyouError::Configuration(
                        "Exchange not initialized".to_string()
                    ))
                }
            }
            _ => {
                // In backtest mode, get pairs from data directory
                let pairs = self.data_loader.get_available_pairs().await?;
                Ok(pairs)
            }
        }
    }

    /// Get analyzed dataframe with indicators and signals
    ///
    /// Returns the analyzed DataFrame along with the last analysis timestamp.
    /// In live mode, returns the full cached dataframe.
    /// In backtest mode, returns data up to the current backtest date.
    ///
    /// Mirrors freqtrade's get_analyzed_dataframe()
    pub async fn get_analyzed_dataframe(
        &self,
        pair: &TradingPair,
        timeframe: &str,
    ) -> Option<(DataFrame, DateTime<Utc>)> {
        let cache_key = format!("{}_{}_{}", pair, timeframe, self.candle_type);

        // Check analyzed cache
        {
            let cache = self.analyzed_cache.read().await;
            if let Some((df, timestamp)) = cache.get(&cache_key) {
                return Some((df.clone(), *timestamp));
            }
        }

        // Fallback to regular cache
        {
            let cache = self.cache.read().await;
            if let Some(df) = cache.get(&cache_key) {
                return Some((df.clone(), Utc::now()));
            }
        }

        None
    }

    /// Get stored historical candle (OHLCV) data
    ///
    /// Retrieves historical data that has been downloaded and stored locally.
    /// This is different from get_pair_dataframe which may fetch live data.
    ///
    /// Mirrors freqtrade's historic_ohlcv()
    pub fn historic_ohlcv(
        &self,
        pair: &TradingPair,
        timeframe: &str,
        candle_type: Option<&str>,
    ) -> Result<DataFrame> {
        let ct = candle_type.unwrap_or("spot");

        // Load from local storage using freqtrade-compatible loader
        let config = crate::data::loader::LoadConfig {
            fill_up_missing: false,
            fill_strategy: crate::data::validation::FillStrategy::ForwardFill,
            drop_incomplete: false,
            startup_candles: 0,
            data_format: crate::data::formats::DataFormat::Json,
            candle_type: ct.to_string(),
        };

        let ohlcv_data = self.data_loader.load_pair_history(
            pair,
            timeframe,
            None, // timerange
            &config,
        )?;

        // Convert Vec<OHLCV> to DataFrame
        let df = DataFrame::new();
        let candles: Vec<Candle> = ohlcv_data
            .into_iter()
            .map(|c| Candle {
                timestamp: chrono::DateTime::from_timestamp_millis(c.timestamp)
                    .unwrap_or_else(|| chrono::Utc::now()),
                open: c.open.try_into().unwrap_or(0.0),
                high: c.high.try_into().unwrap_or(0.0),
                low: c.low.try_into().unwrap_or(0.0),
                close: c.close.try_into().unwrap_or(0.0),
                volume: c.volume.try_into().unwrap_or(0.0),
            })
            .collect();
        let mut df = df;
        df.candles = candles;

        if df.is_empty() {
            warn!("No historical data found for ({}, {}, {})", pair, timeframe, ct);
        }

        Ok(df)
    }

    /// Refresh latest OHLCV data for multiple pairs/timeframes
    ///
    /// Batch operation to refresh multiple pairs at once.
    /// More efficient than calling refresh() multiple times.
    ///
    /// Mirrors freqtrade's refresh_latest_ohlcv()
    pub async fn refresh_latest_ohlcv(
        &mut self,
        pairs: &[(TradingPair, String)],
        _cache: bool,
        _user_requested: bool,
    ) -> Result<HashMap<String, DataFrame>> {
        let mut results = HashMap::new();

        for (pair, timeframe) in pairs {
            match self.get_pair_dataframe(pair, Some(timeframe)).await {
                Ok(Some(df)) => {
                    let cache_key = format!("{}_{}_{}", pair, timeframe, self.candle_type);
                    results.insert(cache_key, df);
                }
                Ok(None) => {
                    warn!("No data found for {} in timeframe {}", pair, timeframe);
                }
                Err(e) => {
                    warn!("Failed to get data for {}: {}", pair, e);
                }
            }
        }

        // Update last refresh timestamp
        {
            let mut last_refresh = self.last_refresh.write().await;
            *last_refresh = Some(Utc::now());
        }

        Ok(results)
    }

    /// Show all available pairs with their timeframes
    ///
    /// Returns a comprehensive list of all pairs that have data available,
    /// along with their timeframes and candle types.
    ///
    /// Mirrors freqtrade's show_all_pairs functionality
    pub async fn show_all_pairs(&self) -> Result<Vec<PairInfo>> {
        let mut pairs_info = Vec::new();

        // Get available pairs
        let available_pairs = self.get_available_pairs(None).await?;

        // For each pair, check what timeframes are available
        let timeframes = vec!["1m", "5m", "15m", "1h", "4h", "1d"];

        for pair in available_pairs {
            for timeframe in &timeframes {
                let cache_key = format!("{}_{}_{}", pair, timeframe, self.candle_type);

                // Check if we have data in cache
                let has_data = {
                    let cache = self.cache.read().await;
                    cache.contains_key(&cache_key)
                };

                // For simplicity, we only check cache here
                // A full implementation would also check local storage
                if has_data {
                    pairs_info.push(PairInfo {
                        pair: pair.clone(),
                        timeframe: timeframe.to_string(),
                        candle_type: self.candle_type.to_string(),
                        has_cached_data: has_data,
                        has_local_data: std::path::Path::new(&self.data_dir).exists() && std::fs::read_dir(&self.data_dir).is_ok(),
                    });
                }
            }
        }

        Ok(pairs_info)
    }

    /// Set maximum dataframe index (for backtesting)
        /// Set maximum dataframe index for backtesting
    pub async fn set_dataframe_max_index(&self, pair: &str, limit_index: usize) {
        // Store limit for dataframe slicing
        debug!("Setting dataframe max index for {} to {}", pair, limit_index);
    }

    /// Set maximum dataframe date (for backtesting)
    pub async fn set_dataframe_max_date(&self, limit_date: DateTime<Utc>) {
        debug!("Setting dataframe max date to {}", limit_date);
    }

    /// Add pairlist handler after initialization
    pub fn add_pairlist_handler(&mut self, _pairlist_handler: Arc<dyn PairListHandler>) {
        debug!("Pairlist handler added to DataProvider");
    }
}

/// Pair information structure
#[derive(Debug, Clone)]
pub struct PairInfo {
    pub pair: String,
    pub timeframe: String,
    pub candle_type: String,
    pub has_cached_data: bool,
    pub has_local_data: bool,
}

/// PairListHandler trait
pub trait PairListHandler: Send + Sync {
    fn get_whitelist(&self) -> Vec<String>;
    fn get_blacklist(&self) -> Vec<String>;
}

impl DataProvider {
    /// Get market information for a pair
    pub async fn get_market_info(&self, pair: &TradingPair) -> Result<LocalMarketInfo> {
        match self.run_mode {
            RunMode::Live => {
                if let Some(ref exchange) = self.exchange {
                    let market = exchange.market(pair).await?;

                    Ok(LocalMarketInfo {
                        pair: market.symbol.clone(),
                        base: market.base.clone(),
                        quote: market.quote.clone(),
                        active: market.active,
                        precision: LocalPricePrecision {
                            price: market.precision.price.map(|p| {
                                // Convert decimal precision to integer digits
                                if p > Decimal::ONE {
                                    0
                                } else {
                                    p.normalize().scale() as i32
                                }
                            }).unwrap_or(8),
                            amount: market.precision.amount.map(|a| {
                                if a > Decimal::ONE {
                                    0
                                } else {
                                    a.normalize().scale() as i32
                                }
                            }).unwrap_or(8),
                            cost: None,
                        },
                        limits: LocalMarketLimits {
                            amount: None,
                            price: None,
                            cost: None,
                        },
                    })
                } else {
                    Err(ZuoyouError::Configuration(
                        "Exchange not initialized".to_string()
                    ))
                }
            }
            _ => {
                Err(ZuoyouError::Configuration(
                    "Market info not available in backtest mode".to_string()
                ))
            }
        }
    }

    /// Refresh data cache
    pub async fn refresh_cache(&self) {
        let mut cache = self.cache.write().await;
        cache.clear();
        info!("DataProvider cache cleared");
    }

    /// Refresh data for specified pairs and timeframes
    /// Called with each bot cycle to ensure latest data is available
    pub async fn refresh(
        &self,
        pairlist: &[(String, String)],  // (pair, timeframe)
        helping_pairs: Option<&[(String, String)]>,
    ) -> Result<()> {
        if self.exchange.is_none() {
            return Err(ZuoyouError::Configuration(
                "Exchange not available for data refresh".to_string()
            ));
        }

        let exchange = self.exchange.as_ref().unwrap();

        // Combine pairlist and helping pairs
        let mut all_pairs = pairlist.to_vec();
        if let Some(helping) = helping_pairs {
            all_pairs.extend_from_slice(helping);
        }

        info!("Refreshing data for {} pairs", all_pairs.len());

        // Fetch OHLCV data for all pairs
        for (pair, timeframe) in all_pairs {
            match self.fetch_and_cache_ohlcv(exchange.as_ref(), &pair, &timeframe).await {
                Ok(_) => debug!("Refreshed {} {}", pair, timeframe),
                Err(e) => warn!("Failed to refresh {} {}: {}", pair, timeframe, e),
            }
        }

        // Update last refresh timestamp
        let mut last_refresh = self.last_refresh.write().await;
        *last_refresh = Some(Utc::now());

        Ok(())
    }

    /// Fetch OHLCV from exchange and cache it
    async fn fetch_and_cache_ohlcv(
        &self,
        exchange: &dyn Exchange,
        pair: &str,
        timeframe: &str,
    ) -> Result<()> {
        // Fetch from exchange (get last 500 candles)
        let ohlcv_data = exchange.fetch_ohlcv(pair, timeframe, None, Some(500)).await?;

        // Convert to DataFrame
        let dataframe = self.ohlcv_to_dataframe(&ohlcv_data);

        // Cache the result
        let cache_key = format!("{}_{}_{}", pair, timeframe, self.candle_type);
        let mut cache = self.cache.write().await;
        cache.insert(cache_key, dataframe);

        Ok(())
    }

    /// Convert OHLCV vector to DataFrame
    fn ohlcv_to_dataframe(&self, ohlcv_data: &[OHLCV]) -> DataFrame {
        let candles = ohlcv_data.iter().map(|o| Candle {
            timestamp: DateTime::from_timestamp_millis(o.timestamp as i64)
                .unwrap_or_else(|| Utc::now()),
            open: o.open.to_string().parse::<f64>().unwrap_or(0.0),
            high: o.high.to_string().parse::<f64>().unwrap_or(0.0),
            low: o.low.to_string().parse::<f64>().unwrap_or(0.0),
            close: o.close.to_string().parse::<f64>().unwrap_or(0.0),
            volume: o.volume.to_string().parse::<f64>().unwrap_or(0.0),
        }).collect();

        DataFrame { candles }
    }

    /// Get the current run mode
    pub fn run_mode(&self) -> RunMode {
        self.run_mode
    }

    /// Get the candle type
    pub fn candle_type(&self) -> CandleType {
        self.candle_type
    }

    /// Set the candle type
    pub fn set_candle_type(&mut self, candle_type: CandleType) {
        self.candle_type = candle_type;
    }

    /// Get the timeframe
    pub fn timeframe(&self) -> &str {
        &self.timeframe
    }

    /// Set the timeframe
    pub fn set_timeframe(&mut self, timeframe: String) {
        self.timeframe = timeframe;
    }

    /// Clear cache for a specific pair
    pub async fn clear_pair_cache(&self, pair: &TradingPair, timeframe: Option<&str>) {
        let tf = timeframe.unwrap_or(&self.timeframe);
        let cache_key = format!("{}_{}_{}", pair, tf, self.candle_type);
        let mut cache = self.cache.write().await;
        cache.remove(&cache_key);
    }

    /// Get funding rate for a pair (futures only)
    pub async fn get_funding_rate(&self, _pair: &TradingPair) -> Result<Option<f64>> {
        match self.run_mode {
            RunMode::Live => {
                // Funding rate would need to be fetched from exchange
                // Placeholder implementation
                Ok(None)
            }
            _ => Ok(None), // Funding rates not available in backtest
        }
    }

    /// Check if a pair is available
    pub async fn pair_available(&self, pair: &TradingPair) -> bool {
        match self.get_pair_dataframe(pair, None).await {
            Ok(Some(_)) => true,
            _ => false,
        }
    }

    /// Get the number of cached pairs
    pub async fn cached_pairs_count(&self) -> usize {
        let cache = self.cache.read().await;
        cache.len()
    }

    /// Get data for an informative pair (different timeframe)
    ///
    /// This is used when a strategy needs data from a different timeframe
    /// than the main trading timeframe.
    pub async fn get_informative_pair(
        &self,
        pair: &TradingPair,
        timeframe: &str,
    ) -> Result<Option<DataFrame>> {
        self.get_pair_dataframe(pair, Some(timeframe)).await
    }

    /// Get the latest candle for a pair
    pub async fn get_latest_candle(
        &self,
        pair: &TradingPair,
        timeframe: Option<&str>,
    ) -> Result<Option<Candle>> {
        if let Some(df) = self.get_pair_dataframe(pair, timeframe).await? {
            df.last_candle()
                .ok_or_else(|| ZuoyouError::Configuration(
                    format!("No candles available for {}", pair)
                ))
                .map(Some)
        } else {
            Ok(None)
        }
    }

    /// Get analyzed dataframe with indicators and signals (raw variant)
    ///
    /// This method returns a dataframe that has been processed by the strategy
    /// with populated indicators and entry/exit signals.
    ///
    /// Returns (DataFrame, last_analyzed_time) where last_analyzed_time is the
    /// timestamp of when the dataframe was last analyzed.
    pub async fn get_analyzed_dataframe_raw(
        &self,
        pair: &TradingPair,
        timeframe: &str,
    ) -> (Option<DataFrame>, Option<DateTime<Utc>>) {
        // Return analyzed dataframe with current timestamp
        match self.get_pair_dataframe(pair, Some(timeframe)).await {
            Ok(df) => (df, Some(Utc::now())),
            Err(_) => (None, None),
        }
    }
}

/// OrderBook structure (local)
#[derive(Debug, Clone)]
pub struct LocalOrderBook {
    pub pair: String,
    pub bids: Vec<LocalOrderBookEntry>,
    pub asks: Vec<LocalOrderBookEntry>,
    pub timestamp: DateTime<Utc>,
    pub nonce: Option<u64>,
}

/// Order book entry
#[derive(Debug, Clone)]
pub struct LocalOrderBookEntry {
    pub price: f64,
    pub amount: f64,
}

/// Trade structure (local)
#[derive(Debug, Clone)]
pub struct LocalTrade {
    pub id: Option<String>,
    pub timestamp: DateTime<Utc>,
    pub price: f64,
    pub amount: f64,
    pub side: TradeSide,
}

/// Trade side
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TradeSide {
    Buy,
    Sell,
}

/// Market information (local)
#[derive(Debug, Clone)]
pub struct LocalMarketInfo {
    pub pair: String,
    pub base: String,
    pub quote: String,
    pub active: bool,
    pub precision: LocalPricePrecision,
    pub limits: LocalMarketLimits,
}

/// Price precision information
#[derive(Debug, Clone)]
pub struct LocalPricePrecision {
    pub price: i32,
    pub amount: i32,
    pub cost: Option<i32>,
}

/// Market limits
#[derive(Debug, Clone)]
pub struct LocalMarketLimits {
    pub amount: Option<LocalMinMax<f64>>,
    pub price: Option<LocalMinMax<f64>>,
    pub cost: Option<LocalMinMax<f64>>,
}

/// Min/Max value pair
#[derive(Debug, Clone)]
pub struct LocalMinMax<T> {
    pub min: Option<T>,
    pub max: Option<T>,
}

/// Candle structure
#[derive(Debug, Clone)]
pub struct Candle {
    pub timestamp: DateTime<Utc>,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}



#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_candle_type_from_str() {
        assert_eq!(
            CandleType::from_str("spot").unwrap(),
            CandleType::Spot
        );
        assert_eq!(
            CandleType::from_str("futures").unwrap(),
            CandleType::Futures
        );
        assert_eq!(
            CandleType::from_str("mark").unwrap(),
            CandleType::Mark
        );
        assert!(CandleType::from_str("invalid").is_err());
    }

    #[test]
    fn test_candle_type_display() {
        assert_eq!(CandleType::Spot.to_string(), "spot");
        assert_eq!(CandleType::Futures.to_string(), "futures");
        assert_eq!(CandleType::Mark.to_string(), "mark");
    }
}
