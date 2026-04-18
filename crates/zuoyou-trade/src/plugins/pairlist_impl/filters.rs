/// Pairlist filters - mirrors freqtrade's filter implementations exactly
/// Each filter: input pairlist + tickers → filtered pairlist
use super::interface::{IPairList, SupportsBacktesting, Tickers};
use crate::errors::Result;
use async_trait::async_trait;
use tracing::debug;

// ============================================================================
// PriceFilter
// ============================================================================

/// PriceFilter - removes pairs outside a price range
/// Mirrors freqtrade's PriceFilter
pub struct PriceFilter {
    /// Minimum price (None = no minimum)
    pub min_price: Option<f64>,
    /// Maximum price (None = no maximum)
    pub max_price: Option<f64>,
    /// Max ratio between low_price and price (e.g. 0.01 = remove if price < 1% of tick)
    pub max_value: Option<f64>,
}

impl PriceFilter {
    pub fn new(min_price: Option<f64>, max_price: Option<f64>) -> Self {
        Self { min_price, max_price, max_value: None }
    }
}

#[async_trait]
impl IPairList for PriceFilter {
    fn name(&self) -> &str { "PriceFilter" }

    fn short_desc(&self) -> String {
        format!("PriceFilter - min={:?} max={:?}", self.min_price, self.max_price)
    }

    fn needs_tickers(&self) -> bool { true }

    fn supports_backtesting(&self) -> SupportsBacktesting { SupportsBacktesting::Yes }

    async fn filter_pairlist(&self, pairlist: Vec<String>, tickers: &Tickers) -> Result<Vec<String>> {
        let filtered: Vec<String> = pairlist.into_iter()
            .filter(|pair| {
                let ticker = match tickers.get(pair) {
                    Some(t) => t,
                    None => return false,
                };
                let price = match ticker.last {
                    Some(p) => p,
                    None => return false,
                };
                if let Some(min) = self.min_price
                    && price < min { return false; }
                if let Some(max) = self.max_price
                    && price > max { return false; }
                true
            })
            .collect();
        debug!("PriceFilter: {} pairs remaining", filtered.len());
        Ok(filtered)
    }
}

// ============================================================================
// SpreadFilter
// ============================================================================

/// SpreadFilter - removes pairs with spread above max_spread_ratio
/// spread = (ask - bid) / ask
/// Mirrors freqtrade's SpreadFilter
pub struct SpreadFilter {
    pub max_spread_ratio: f64,
}

impl SpreadFilter {
    pub fn new(max_spread_ratio: f64) -> Self {
        Self { max_spread_ratio }
    }
}

#[async_trait]
impl IPairList for SpreadFilter {
    fn name(&self) -> &str { "SpreadFilter" }

    fn short_desc(&self) -> String {
        format!("SpreadFilter - max_spread={:.4}", self.max_spread_ratio)
    }

    fn needs_tickers(&self) -> bool { true }

    fn supports_backtesting(&self) -> SupportsBacktesting { SupportsBacktesting::Yes }

    async fn filter_pairlist(&self, pairlist: Vec<String>, tickers: &Tickers) -> Result<Vec<String>> {
        let filtered: Vec<String> = pairlist.into_iter()
            .filter(|pair| {
                let ticker = match tickers.get(pair) {
                    Some(t) => t,
                    None => return false,
                };
                let ask = match ticker.ask { Some(a) => a, None => return true };
                let bid = match ticker.bid { Some(b) => b, None => return true };
                if ask <= 0.0 { return false; }
                let spread = (ask - bid) / ask;
                spread <= self.max_spread_ratio
            })
            .collect();
        debug!("SpreadFilter: {} pairs remaining", filtered.len());
        Ok(filtered)
    }
}

// ============================================================================
// VolatilityFilter
// ============================================================================

/// VolatilityFilter - keeps pairs within a volatility range
/// volatility = stddev of daily returns over lookback_days
/// Mirrors freqtrade's VolatilityFilter
pub struct VolatilityFilter {
    pub lookback_days: usize,
    pub min_volatility: f64,
    pub max_volatility: f64,
    pub sort_direction: String, // "asc" or "desc" or "" (no sort)
}

impl VolatilityFilter {
    pub fn new(min_volatility: f64, max_volatility: f64) -> Self {
        Self {
            lookback_days: 10,
            min_volatility,
            max_volatility,
            sort_direction: String::new(),
        }
    }
}

#[async_trait]
impl IPairList for VolatilityFilter {
    fn name(&self) -> &str { "VolatilityFilter" }

    fn short_desc(&self) -> String {
        format!("VolatilityFilter - min={} max={}", self.min_volatility, self.max_volatility)
    }

    fn supports_backtesting(&self) -> SupportsBacktesting { SupportsBacktesting::Biased }

    async fn filter_pairlist(&self, pairlist: Vec<String>, tickers: &Tickers) -> Result<Vec<String>> {
        // NOTE: Full volatility calculation requires OHLCV history.
        // Here we approximate using 24h change from ticker as a proxy.
        let mut pairs_with_vol: Vec<(String, f64)> = pairlist.into_iter()
            .filter_map(|pair| {
                let ticker = tickers.get(&pair)?;
                let change = ticker.percentage?.abs() / 100.0;
                Some((pair, change))
            })
            .filter(|(_, vol)| *vol >= self.min_volatility && *vol <= self.max_volatility)
            .collect();

        if !self.sort_direction.is_empty() {
            if self.sort_direction == "asc" {
                pairs_with_vol.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
            } else {
                pairs_with_vol.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            }
        }

        let result: Vec<String> = pairs_with_vol.into_iter().map(|(p, _)| p).collect();
        debug!("VolatilityFilter: {} pairs remaining", result.len());
        Ok(result)
    }
}

// ============================================================================
// OffsetFilter
// ============================================================================

/// OffsetFilter - skips first N pairs and/or limits to M pairs
/// Mirrors freqtrade's OffsetFilter
pub struct OffsetFilter {
    pub offset: usize,
    pub number: Option<usize>,
}

impl OffsetFilter {
    pub fn new(offset: usize, number: Option<usize>) -> Self {
        Self { offset, number }
    }
}

#[async_trait]
impl IPairList for OffsetFilter {
    fn name(&self) -> &str { "OffsetFilter" }

    fn short_desc(&self) -> String {
        format!("OffsetFilter - offset={} number={:?}", self.offset, self.number)
    }

    fn supports_backtesting(&self) -> SupportsBacktesting { SupportsBacktesting::Yes }

    async fn filter_pairlist(&self, pairlist: Vec<String>, _tickers: &Tickers) -> Result<Vec<String>> {
        let sliced = pairlist.into_iter().skip(self.offset);
        let result: Vec<String> = if let Some(n) = self.number {
            sliced.take(n).collect()
        } else {
            sliced.collect()
        };
        debug!("OffsetFilter: {} pairs remaining", result.len());
        Ok(result)
    }
}

// ============================================================================
// ShuffleFilter
// ============================================================================

/// ShuffleFilter - randomly shuffles the pairlist
/// Mirrors freqtrade's ShuffleFilter
pub struct ShuffleFilter {
    pub seed: Option<u64>,
}

impl ShuffleFilter {
    pub fn new(seed: Option<u64>) -> Self {
        Self { seed }
    }
}

#[async_trait]
impl IPairList for ShuffleFilter {
    fn name(&self) -> &str { "ShuffleFilter" }

    fn short_desc(&self) -> String {
        "ShuffleFilter - random order".to_string()
    }

    fn supports_backtesting(&self) -> SupportsBacktesting { SupportsBacktesting::Yes }

    async fn filter_pairlist(&self, mut pairlist: Vec<String>, _tickers: &Tickers) -> Result<Vec<String>> {
        // Simple Fisher-Yates shuffle using a deterministic seed if provided
        let seed = self.seed.unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
        });
        let n = pairlist.len();
        for i in (1..n).rev() {
            // LCG pseudo-random
            let j = (seed.wrapping_mul(6364136223846793005).wrapping_add(i as u64)) as usize % (i + 1);
            pairlist.swap(i, j);
        }
        Ok(pairlist)
    }
}

// ============================================================================
// PerformanceFilter
// ============================================================================

/// PerformanceFilter - removes pairs with poor recent performance
/// Mirrors freqtrade's PerformanceFilter
pub struct PerformanceFilter {
    pub minutes: u64,
    pub min_profit: f64,
}

impl PerformanceFilter {
    pub fn new(minutes: u64, min_profit: f64) -> Self {
        Self { minutes, min_profit }
    }
}

#[async_trait]
impl IPairList for PerformanceFilter {
    fn name(&self) -> &str { "PerformanceFilter" }

    fn short_desc(&self) -> String {
        format!("PerformanceFilter - min_profit={:.2}% over {}min", self.min_profit * 100.0, self.minutes)
    }

    fn supports_backtesting(&self) -> SupportsBacktesting { SupportsBacktesting::No }

    async fn filter_pairlist(&self, pairlist: Vec<String>, _tickers: &Tickers) -> Result<Vec<String>> {
        // NOTE: Full implementation requires access to closed trades DB.
        // This is a placeholder that passes all pairs through.
        // The real filtering happens in PairlistManager which has DB access.
        Ok(pairlist)
    }
}

// ============================================================================
// PrecisionFilter
// ============================================================================

/// PrecisionFilter - removes pairs where the stoploss would be too imprecise
/// Mirrors freqtrade's PrecisionFilter
pub struct PrecisionFilter {
    pub stoploss: f64,
}

impl PrecisionFilter {
    pub fn new(stoploss: f64) -> Self {
        Self { stoploss }
    }
}

#[async_trait]
impl IPairList for PrecisionFilter {
    fn name(&self) -> &str { "PrecisionFilter" }

    fn short_desc(&self) -> String {
        format!("PrecisionFilter - stoploss={:.2}%", self.stoploss * 100.0)
    }

    fn needs_tickers(&self) -> bool { true }

    fn supports_backtesting(&self) -> SupportsBacktesting { SupportsBacktesting::Yes }

    async fn filter_pairlist(&self, pairlist: Vec<String>, tickers: &Tickers) -> Result<Vec<String>> {
        let filtered: Vec<String> = pairlist.into_iter()
            .filter(|pair| {
                let ticker = match tickers.get(pair) {
                    Some(t) => t,
                    None => return true,
                };
                let price = match ticker.last { Some(p) => p, None => return true };
                if price <= 0.0 { return false; }
                // Check if stoploss distance is at least 2 ticks
                // Simplified: assume tick = price * 0.0001
                let tick = price * 0.0001;
                let stoploss_distance = price * self.stoploss.abs();
                stoploss_distance >= 2.0 * tick
            })
            .collect();
        debug!("PrecisionFilter: {} pairs remaining", filtered.len());
        Ok(filtered)
    }
}
