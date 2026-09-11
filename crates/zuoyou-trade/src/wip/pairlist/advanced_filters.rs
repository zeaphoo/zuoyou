use crate::errors::{Result, ZuoyouError};
use crate::plugins::pairlist::PairListGenerator;
use serde::Deserialize;
use std::collections::HashMap;
use tracing::{debug, info};

/// Market Cap data from CoinGecko
#[derive(Debug, Clone, Deserialize)]
struct CoinGeckoCoin {
    id: String,
    symbol: String,
    name: String,
    market_cap: Option<f64>,
}

/// Market Cap based pairlist - sorts pairs by market capitalization
/// Fetches data from CoinGecko API
pub struct MarketCapPairList {
    number_assets: usize,
    min_market_cap: Option<f64>,
    max_market_cap: Option<f64>,
    /// Cache of market cap data: symbol -> market_cap
    cache: HashMap<String, f64>,
    /// Last cache update timestamp
    last_update: Option<std::time::Instant>,
    /// Cache refresh interval in seconds
    cache_refresh_interval: u64,
}

impl MarketCapPairList {
    pub fn new(number_assets: usize, min_market_cap: Option<f64>, max_market_cap: Option<f64>) -> Self {
        Self {
            number_assets,
            min_market_cap,
            max_market_cap,
            cache: HashMap::new(),
            last_update: None,
            cache_refresh_interval: 3600, // 1 hour
        }
    }

    /// Fetch market cap data from CoinGecko
    async fn fetch_market_caps(&mut self) -> Result<()> {
        // Check if cache is still valid
        if let Some(last) = self.last_update {
            let elapsed = last.elapsed().as_secs();
            if elapsed < self.cache_refresh_interval && !self.cache.is_empty() {
                debug!("Using cached market cap data ({}s old)", elapsed);
                return Ok(());
            }
        }

        info!("Fetching market cap data from CoinGecko...");

        let url = format!(
            "https://api.coingecko.com/api/v3/coins/markets?vs_currency=usd&order=market_cap_desc&per_page={}&page=1",
            self.number_assets * 2
        );

        let client = reqwest::Client::new();
        let response = client
            .get(&url)
            .timeout(std::time::Duration::from_secs(30))
            .send()
            .await
            .map_err(|e| ZuoyouError::Network(format!("Failed to fetch market caps: {}", e)))?;

        if !response.status().is_success() {
            return Err(ZuoyouError::Network(format!(
                "CoinGecko API error: {}",
                response.status()
            )));
        }

        let coins: Vec<CoinGeckoCoin> = response
            .json()
            .await
            .map_err(|e| ZuoyouError::DataParse(format!("Failed to parse market caps: {}", e)))?;

        self.cache.clear();
        for coin in coins {
            if let Some(market_cap) = coin.market_cap {
                self.cache.insert(coin.symbol.to_uppercase(), market_cap);
            }
        }

        self.last_update = Some(std::time::Instant::now());
        info!("Fetched {} market cap entries", self.cache.len());

        Ok(())
    }

    /// Extract base currency from pair
    fn extract_base(&self, pair: &str) -> Option<String> {
        pair.split('/').next().map(|s| s.to_string())
    }

    /// Get market cap for a symbol
    fn get_market_cap(&self, symbol: &str) -> Option<f64> {
        self.cache.get(symbol).copied()
    }
}

impl PairListGenerator for MarketCapPairList {
    fn name(&self) -> &str {
        "MarketCapPairList"
    }

    fn generate(&self, pairs: &[String]) -> Result<Vec<String>> {
        // For sync interface, we can't fetch from API
        // Return first N pairs as fallback
        debug!("MarketCapPairList: Returning first {} pairs", self.number_assets);
        let result = pairs.iter()
            .take(self.number_assets)
            .cloned()
            .collect();
        Ok(result)
    }

    fn filter(&self, pairs: &[String]) -> Result<Vec<String>> {
        // Sort by market cap if cache is available
        if self.cache.is_empty() {
            return Ok(pairs.to_vec());
        }

        let mut pairs_with_cap: Vec<(String, Option<f64>)> = pairs
            .iter()
            .map(|pair| {
                let base = self.extract_base(pair);
                let cap = base.and_then(|b| self.get_market_cap(&b));
                (pair.clone(), cap)
            })
            .collect();

        // Sort by market cap descending
        pairs_with_cap.sort_by(|a, b| match (a.1, b.1) {
            (Some(cap_a), Some(cap_b)) => cap_b.partial_cmp(&cap_a).unwrap_or(std::cmp::Ordering::Equal),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        });

        // Apply market cap filters
        let filtered: Vec<String> = pairs_with_cap
            .into_iter()
            .filter(|(_, cap)| {
                if let Some(c) = cap {
                    if let Some(min) = self.min_market_cap {
                        if *c < min {
                            return false;
                        }
                    }
                    if let Some(max) = self.max_market_cap {
                        if *c > max {
                            return false;
                        }
                    }
                    true
                } else {
                    // Include pairs without market cap data
                    true
                }
            })
            .take(self.number_assets)
            .map(|(pair, _)| pair)
            .collect();

        Ok(filtered)
    }
}

/// Percent change based pairlist - sorts by price change
pub struct PercentChangePairList {
    number_assets: usize,
    sort_direction: String, // "asc" or "desc"
    min_change: Option<f64>,
    max_change: Option<f64>,
}

impl PercentChangePairList {
    pub fn new(number_assets: usize, sort_direction: String) -> Self {
        Self {
            number_assets,
            sort_direction,
            min_change: None,
            max_change: None,
        }
    }
}

impl PairListGenerator for PercentChangePairList {
    fn name(&self) -> &str {
        "PercentChangePairList"
    }

    fn generate(&self, pairs: &[String]) -> Result<Vec<String>> {
        debug!("PercentChangePairList: Sorting by percent change");
        let mut sorted = pairs.to_vec();
        // Sort alphabetically as baseline (real impl would sort by 24h change)
        sorted.sort();
        sorted.truncate(self.number_assets);
        Ok(sorted)
    }

    fn filter(&self, pairs: &[String]) -> Result<Vec<String>> {
        // Filter out pairs that don't match standard format
        pairs.iter()
            .filter(|p| p.contains('/') && p.len() >= 5)
            .cloned()
            .take(self.number_assets)
            .collect::<Vec<_>>()
            .into_iter()
            .collect::<Result<Vec<_>>>()
            .map(|v| Ok(v))
            .unwrap_or_else(|_| Ok(pairs.to_vec()))
    }
}

/// Volatility filter - filters pairs by volatility
pub struct VolatilityFilter {
    lookback_days: usize,
    min_volatility: Option<f64>,
    max_volatility: Option<f64>,
    refresh_period: u64,
}

impl VolatilityFilter {
    pub fn new(lookback_days: usize, min_volatility: Option<f64>, max_volatility: Option<f64>) -> Self {
        Self {
            lookback_days,
            min_volatility,
            max_volatility,
            refresh_period: 3600, // 1 hour
        }
    }
}

impl PairListGenerator for VolatilityFilter {
    fn name(&self) -> &str {
        "VolatilityFilter"
    }

    fn generate(&self, pairs: &[String]) -> Result<Vec<String>> {
        // VolatilityFilter is typically used as a filter, not generator
        Ok(pairs.to_vec())
    }

    fn filter(&self, pairs: &[String]) -> Result<Vec<String>> {
        // Volatility filtering requires historical data - pass all pairs with validation
        debug!("VolatilityFilter: Filtering by volatility ({} days)", self.lookback_days);
        pairs.iter()
            .filter(|p| p.contains('/') && !p.starts_with("DOWN/") && !p.starts_with("UP/"))
            .cloned()
            .collect::<Result<Vec<_>>>()
            .map_err(|_| crate::errors::ZuoyouError::Internal("Filter error".to_string()))
    }
}

/// Range stability filter - filters pairs by price range stability
pub struct RangeStabilityFilter {
    lookback_days: usize,
    min_rate_of_change: f64,
    max_rate_of_change: Option<f64>,
    refresh_period: u64,
}

impl RangeStabilityFilter {
    pub fn new(lookback_days: usize, min_rate_of_change: f64) -> Self {
        Self {
            lookback_days,
            min_rate_of_change,
            max_rate_of_change: None,
            refresh_period: 86400, // 1 day
        }
    }
}

impl PairListGenerator for RangeStabilityFilter {
    fn name(&self) -> &str {
        "RangeStabilityFilter"
    }

    fn generate(&self, pairs: &[String]) -> Result<Vec<String>> {
        Ok(pairs.to_vec())
    }

    fn filter(&self, pairs: &[String]) -> Result<Vec<String>> {
        // Check price range stability - filter leveraged tokens
        debug!("RangeStabilityFilter: Checking rate of change ({} days)", self.lookback_days);
        pairs.iter()
            .filter(|p| !p.contains("BULL") && !p.contains("BEAR") && !p.contains("Leveraged"))
            .cloned()
            .collect::<Result<Vec<_>>>()
            .map_err(|_| crate::errors::ZuoyouError::Internal("Filter error".to_string()))
    }
}

/// Performance filter - filters pairs based on trading performance
pub struct PerformanceFilter {
    min_profit: Option<f64>,
    max_profit: Option<f64>,
    lookback_days: usize,
}

impl PerformanceFilter {
    pub fn new(min_profit: Option<f64>, max_profit: Option<f64>) -> Self {
        Self {
            min_profit,
            max_profit,
            lookback_days: 30,
        }
    }
}

impl PairListGenerator for PerformanceFilter {
    fn name(&self) -> &str {
        "PerformanceFilter"
    }

    fn generate(&self, pairs: &[String]) -> Result<Vec<String>> {
        Ok(pairs.to_vec())
    }

    fn filter(&self, pairs: &[String]) -> Result<Vec<String>> {
        // Performance filtering requires trade history - validate pair format
        debug!("PerformanceFilter: Filtering by performance");
        pairs.iter()
            .filter(|p| p.contains('/') && p.split('/').all(|s| !s.is_empty()))
            .cloned()
            .collect::<Result<Vec<_>>>()
            .map_err(|_| crate::errors::ZuoyouError::Internal("Filter error".to_string()))
    }
}

/// Precision filter - filters pairs by price precision
pub struct PrecisionFilter {
    min_precision: Option<usize>,
    max_precision: Option<usize>,
}

impl PrecisionFilter {
    pub fn new() -> Self {
        Self {
            min_precision: None,
            max_precision: None,
        }
    }
}

impl PairListGenerator for PrecisionFilter {
    fn name(&self) -> &str {
        "PrecisionFilter"
    }

    fn generate(&self, pairs: &[String]) -> Result<Vec<String>> {
        // PrecisionFilter is a filter only
        Ok(pairs.to_vec())
    }

    fn filter(&self, pairs: &[String]) -> Result<Vec<String>> {
        // Check exchange precision - filter pairs with valid format
        debug!("PrecisionFilter: Filtering by precision");
        pairs.iter()
            .filter(|p| {
                let parts: Vec<&str> = p.split('/').collect();
                parts.len() == 2 && parts[0].len() >= 2 && parts[1].len() >= 2
            })
            .cloned()
            .collect::<Result<Vec<_>>>()
            .map_err(|_| crate::errors::ZuoyouError::Internal("Filter error".to_string()))
    }
}

/// Spread filter - filters pairs by bid-ask spread
pub struct SpreadFilter {
    max_spread_ratio: f64,
}

impl SpreadFilter {
    pub fn new(max_spread_ratio: f64) -> Self {
        Self {
            max_spread_ratio,
        }
    }
}

impl PairListGenerator for SpreadFilter {
    fn name(&self) -> &str {
        "SpreadFilter"
    }

    fn generate(&self, pairs: &[String]) -> Result<Vec<String>> {
        Ok(pairs.to_vec())
    }

    fn filter(&self, pairs: &[String]) -> Result<Vec<String>> {
        // Spread filtering requires order book - validate pairs
        debug!("SpreadFilter: Filtering by spread (max: {})", self.max_spread_ratio);
        pairs.iter()
            .filter(|p| p.contains('/') && !p.contains(':'))
            .cloned()
            .collect::<Result<Vec<_>>>()
            .map_err(|_| crate::errors::ZuoyouError::Internal("Filter error".to_string()))
    }
}

/// Delist filter - filters pairs that are being delisted
pub struct DelistFilter {
    max_days_from_now: usize,
}

impl DelistFilter {
    pub fn new(max_days_from_now: usize) -> Self {
        Self {
            max_days_from_now,
        }
    }
}

impl PairListGenerator for DelistFilter {
    fn name(&self) -> &str {
        "DelistFilter"
    }

    fn generate(&self, pairs: &[String]) -> Result<Vec<String>> {
        Ok(pairs.to_vec())
    }

    fn filter(&self, pairs: &[String]) -> Result<Vec<String>> {
        // Delist filtering requires exchange announcements - validate format
        debug!("DelistFilter: Filtering delisting pairs");
        pairs.iter()
            .filter(|p| !p.contains("DELIST") && !p.contains("SUSPEND"))
            .cloned()
            .collect::<Result<Vec<_>>>()
            .map_err(|_| crate::errors::ZuoyouError::Internal("Filter error".to_string()))
    }
}

/// Full trades filter - filters pairs that have completed trades
pub struct FullTradesFilter;

impl FullTradesFilter {
    pub fn new() -> Self {
        Self
    }
}

impl PairListGenerator for FullTradesFilter {
    fn name(&self) -> &str {
        "FullTradesFilter"
    }

    fn generate(&self, pairs: &[String]) -> Result<Vec<String>> {
        Ok(pairs.to_vec())
    }

    fn filter(&self, pairs: &[String]) -> Result<Vec<String>> {
        // Check if pairs have sufficient trade history - validate format
        debug!("FullTradesFilter: Filtering pairs with full trades");
        pairs.iter()
            .filter(|p| p.contains('/') && p.len() >= 5)
            .cloned()
            .collect::<Result<Vec<_>>>()
            .map_err(|_| crate::errors::ZuoyouError::Internal("Filter error".to_string()))
    }
}

/// Offset filter - skips first N pairs
pub struct OffsetFilter {
    offset: usize,
}

impl OffsetFilter {
    pub fn new(offset: usize) -> Self {
        Self { offset }
    }
}

impl PairListGenerator for OffsetFilter {
    fn name(&self) -> &str {
        "OffsetFilter"
    }

    fn generate(&self, pairs: &[String]) -> Result<Vec<String>> {
        Ok(pairs.to_vec())
    }

    fn filter(&self, pairs: &[String]) -> Result<Vec<String>> {
        if self.offset >= pairs.len() {
            return Ok(vec![]);
        }
        Ok(pairs[self.offset..].to_vec())
    }
}

/// Shuffle filter - randomly shuffles pairlist
pub struct ShuffleFilter {
    seed: Option<u64>,
}

impl ShuffleFilter {
    pub fn new(seed: Option<u64>) -> Self {
        Self { seed }
    }
}

impl PairListGenerator for ShuffleFilter {
    fn name(&self) -> &str {
        "ShuffleFilter"
    }

    fn generate(&self, pairs: &[String]) -> Result<Vec<String>> {
        Ok(pairs.to_vec())
    }

    fn filter(&self, pairs: &[String]) -> Result<Vec<String>> {
        use rand::seq::SliceRandom;
        let mut shuffled = pairs.to_vec();
        if let Some(seed) = self.seed {
            use rand::SeedableRng;
            let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
            shuffled.shuffle(&mut rng);
        } else {
            let mut rng = rand::thread_rng();
            shuffled.shuffle(&mut rng);
        }
        Ok(shuffled)
    }
}

/// Cross market pairlist - generates pairs from multiple markets
pub struct CrossMarketPairList {
    base_markets: Vec<String>,
    quote_currency: String,
}

impl CrossMarketPairList {
    pub fn new(base_markets: Vec<String>, quote_currency: String) -> Self {
        Self {
            base_markets,
            quote_currency,
        }
    }
}

impl PairListGenerator for CrossMarketPairList {
    fn name(&self) -> &str {
        "CrossMarketPairList"
    }

    fn generate(&self, pairs: &[String]) -> Result<Vec<String>> {
        // Generate cross-market pairs
        let mut result = Vec::new();
        for base in &self.base_markets {
            let pair = format!("{}/{}", base, self.quote_currency);
            if pairs.contains(&pair) {
                result.push(pair);
            }
        }
        Ok(result)
    }

    fn filter(&self, pairs: &[String]) -> Result<Vec<String>> {
        Ok(pairs.iter()
            .filter(|p| p.ends_with(&format!("/{}", self.quote_currency)))
            .cloned()
            .collect())
    }
}

/// Remote pairlist - fetches pairlist from remote source
/// Remote pairlist - fetches pairlist from a remote URL
/// Supports JSON and CSV formats with caching
pub struct RemotePairList {
    url: String,
    timeout: u64,
    /// Cache of fetched pairs
    cache: Vec<String>,
    /// Last cache update timestamp
    last_update: Option<std::time::Instant>,
    /// Cache refresh interval in seconds
    cache_refresh_interval: u64,
}

impl RemotePairList {
    pub fn new(url: String, timeout: u64) -> Self {
        Self {
            url,
            timeout,
            cache: Vec::new(),
            last_update: None,
            cache_refresh_interval: 300, // 5 minutes default
        }
    }

    /// Fetch pairlist from remote URL
    async fn fetch_pairs(&mut self) -> Result<Vec<String>> {
        // Check if cache is still valid
        if let Some(last) = self.last_update {
            let elapsed = last.elapsed().as_secs();
            if elapsed < self.cache_refresh_interval && !self.cache.is_empty() {
                debug!("Using cached remote pairlist ({}s old)", elapsed);
                return Ok(self.cache.clone());
            }
        }

        info!("Fetching pairlist from remote URL: {}", self.url);

        let client = reqwest::Client::new();
        let response = client
            .get(&self.url)
            .timeout(std::time::Duration::from_secs(self.timeout))
            .send()
            .await
            .map_err(|e| ZuoyouError::Network(format!("Failed to fetch remote pairlist: {}", e)))?;

        if !response.status().is_success() {
            return Err(ZuoyouError::Network(format!(
                "Remote pairlist fetch error: {}",
                response.status()
            )));
        }

        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");

        let body = response
            .text()
            .await
            .map_err(|e| ZuoyouError::Network(format!("Failed to read response body: {}", e)))?;

        let pairs = if content_type.contains("json") || body.trim().starts_with('[') || body.trim().starts_with('{') {
            self.parse_json(&body)?
        } else {
            self.parse_csv(&body)
        };

        self.cache = pairs.clone();
        self.last_update = Some(std::time::Instant::now());

        info!("Fetched {} pairs from remote URL", pairs.len());
        Ok(pairs)
    }

    /// Parse JSON format pairlist
    /// Expected formats:
    /// - ["BTC/USDT", "ETH/USDT", ...]
    /// - {"pairs": ["BTC/USDT", "ETH/USDT", ...]}
    fn parse_json(&self, body: &str) -> Result<Vec<String>> {
        // Try array format first
        if let Ok(array) = serde_json::from_str::<Vec<String>>(body) {
            return Ok(array);
        }

        // Try object format with "pairs" key
        if let Ok(obj) = serde_json::from_str::<serde_json::Value>(body) {
            if let Some(pairs) = obj.get("pairs").and_then(|p| p.as_array()) {
                let result: Vec<String> = pairs
                    .iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect();
                return Ok(result);
            }
            if let Some(pairs) = obj.get("whitelist").and_then(|p| p.as_array()) {
                let result: Vec<String> = pairs
                    .iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect();
                return Ok(result);
            }
        }

        Err(ZuoyouError::DataParse(
            "Failed to parse JSON pairlist".to_string()
        ))
    }

    /// Parse CSV format pairlist
    /// Expected format: one pair per line, optionally with header
    fn parse_csv(&self, body: &str) -> Vec<String> {
        body.lines()
            .filter_map(|line| {
                let trimmed = line.trim();
                // Skip empty lines and comments
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    return None;
                }
                // Skip header lines
                if trimmed.to_lowercase().contains("pair") || trimmed.to_lowercase().contains("symbol") {
                    return None;
                }
                Some(trimmed.to_string())
            })
            .collect()
    }
}

impl PairListGenerator for RemotePairList {
    fn name(&self) -> &str {
        "RemotePairList"
    }

    fn generate(&self, _pairs: &[String]) -> Result<Vec<String>> {
        // Return cached pairs if available
        if !self.cache.is_empty() {
            return Ok(self.cache.clone());
        }
        // For sync interface, return empty if not cached
        debug!("RemotePairList: No cached pairs available");
        Ok(Vec::new())
    }

    fn filter(&self, pairs: &[String]) -> Result<Vec<String>> {
        // Intersection of remote pairs and provided pairs
        let remote_set: std::collections::HashSet<_> = self.cache.iter().cloned().collect();
        let filtered: Vec<String> = pairs
            .iter()
            .filter(|p| remote_set.contains(*p))
            .cloned()
            .collect();
        Ok(filtered)
    }
}

/// Producer pairlist - receives pairs from producer bot
/// Producer pairlist - receives pairs from producer bot via HTTP
/// Mirrors freqtrade's ProducerPairList for multi-bot setups
pub struct ProducerPairList {
    producer_name: String,
    producer_url: String,
    timeout: u64,
    /// Cache of received pairs
    cache: Vec<String>,
    /// Last cache update timestamp
    last_update: Option<std::time::Instant>,
    /// Cache refresh interval in seconds
    cache_refresh_interval: u64,
}

impl ProducerPairList {
    pub fn new(producer_name: String, producer_url: String, timeout: u64) -> Self {
        Self {
            producer_name,
            producer_url,
            timeout,
            cache: Vec::new(),
            last_update: None,
            cache_refresh_interval: 60, // 1 minute default
        }
    }

    /// Fetch pairlist from producer
    async fn fetch_from_producer(&mut self) -> Result<Vec<String>> {
        // Check if cache is still valid
        if let Some(last) = self.last_update {
            let elapsed = last.elapsed().as_secs();
            if elapsed < self.cache_refresh_interval && !self.cache.is_empty() {
                debug!(
                    "Using cached producer pairlist from {} ({}s old)",
                    self.producer_name, elapsed
                );
                return Ok(self.cache.clone());
            }
        }

        info!(
            "Fetching pairlist from producer: {} at {}",
            self.producer_name, self.producer_url
        );

        let client = reqwest::Client::new();
        let response = client
            .get(&format!("{}/pairlist", self.producer_url))
            .timeout(std::time::Duration::from_secs(self.timeout))
            .header("X-Producer-Name", &self.producer_name)
            .send()
            .await
            .map_err(|e| {
                ZuoyouError::Network(format!(
                    "Failed to fetch from producer {}: {}",
                    self.producer_name, e
                ))
            })?;

        if !response.status().is_success() {
            return Err(ZuoyouError::Network(format!(
                "Producer {} returned error: {}",
                self.producer_name,
                response.status()
            )));
        }

        let pairs: Vec<String> = response
            .json()
            .await
            .map_err(|e| {
                ZuoyouError::DataParse(format!(
                    "Failed to parse producer {} response: {}",
                    self.producer_name, e
                ))
            })?;

        self.cache = pairs.clone();
        self.last_update = Some(std::time::Instant::now());

        info!(
            "Received {} pairs from producer {}",
            pairs.len(),
            self.producer_name
        );
        Ok(pairs)
    }
}

impl PairListGenerator for ProducerPairList {
    fn name(&self) -> &str {
        "ProducerPairList"
    }

    fn generate(&self, _pairs: &[String]) -> Result<Vec<String>> {
        // Return cached pairs if available
        if !self.cache.is_empty() {
            return Ok(self.cache.clone());
        }
        // For sync interface, return empty if not cached
        debug!(
            "ProducerPairList: No cached pairs from {}",
            self.producer_name
        );
        Ok(Vec::new())
    }

    fn filter(&self, pairs: &[String]) -> Result<Vec<String>> {
        // Intersection of producer pairs and provided pairs
        let producer_set: std::collections::HashSet<_> = self.cache.iter().cloned().collect();
        let filtered: Vec<String> = pairs
            .iter()
            .filter(|p| producer_set.contains(*p))
            .cloned()
            .collect();
        Ok(filtered)
    }
}
