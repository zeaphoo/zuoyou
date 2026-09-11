/// Phase 9: PairList Filters - Extended Filter Implementations
/// Additional pair filters for comprehensive pair selection

use rust_decimal::Decimal;
use std::collections::HashMap;
use tracing::{debug, warn, info};

/// Base filter result
#[derive(Debug, Clone)]
pub struct FilterResult {
    pub passed: bool,
    pub reason: Option<String>,
}

impl FilterResult {
    pub fn pass() -> Self {
        Self { passed: true, reason: None }
    }

    pub fn fail(reason: &str) -> Self {
        Self {
            passed: false,
            reason: Some(reason.to_string()),
        }
    }
}

/// Pair data for filtering
#[derive(Debug, Clone)]
pub struct PairData {
    pub pair: String,
    pub volume: Decimal,
    pub price: Decimal,
    pub price_change_24h: f64,
    pub volume_change_24h: f64,
    pub spread: f64,
    pub age_days: i64,
    pub market_cap: Option<Decimal>,
    pub quote_volume: Decimal,
    pub bid: Decimal,
    pub ask: Decimal,
}

// =========================================================================
// Age Filter
// =========================================================================

/// AgeFilter - Filter pairs by listing age
/// Only allows pairs that have been listed for a minimum number of days
pub struct AgeFilter {
    min_age_days: i64,
    max_age_days: Option<i64>,
}

impl AgeFilter {
    pub fn new(min_age_days: i64, max_age_days: Option<i64>) -> Self {
        Self { min_age_days, max_age_days }
    }

    pub fn filter(&self, pair: &PairData, exchange_since: &HashMap<String, i64>) -> FilterResult {
        let since = match exchange_since.get(&pair.pair) {
            Some(s) => *s,
            None => {
                warn!("No listing date found for {} - skipping", pair.pair);
                return FilterResult::fail("no_listing_date");
            }
        };

        let now = chrono::Utc::now().timestamp();
        let age_days = (now - since) / 86400;

        if age_days < self.min_age_days {
            debug!("Pair {} is too new ({} days < {} days)", pair.pair, age_days, self.min_age_days);
            return FilterResult::fail(&format!("age_too_short:{}", age_days));
        }

        if let Some(max) = self.max_age_days {
            if age_days > max {
                debug!("Pair {} is too old ({} days > {} days)", pair.pair, age_days, max);
                return FilterResult::fail(&format!("age_too_long:{}", age_days));
            }
        }

        FilterResult::pass()
    }
}

// =========================================================================
// Precision Filter
// =========================================================================

/// PrecisionFilter - Filter pairs with insufficient precision
/// Removes pairs where the minimum tradable amount is too small
pub struct PrecisionFilter {
    min_precision: Option<Decimal>,
}

impl PrecisionFilter {
    pub fn new(min_precision: Option<Decimal>) -> Self {
        Self { min_precision }
    }

    pub fn filter(
        &self,
        pair: &PairData,
        precision_info: &HashMap<String, (Decimal, Decimal)>,
    ) -> FilterResult {
        let (amount_precision, _price_precision) = match precision_info.get(&pair.pair) {
            Some(p) => *p,
            None => return FilterResult::pass(), // No precision data, allow
        };

        // Check if the minimum tradeable amount is reasonable
        if let Some(min) = self.min_precision {
            if amount_precision > min {
                debug!("Pair {} has insufficient precision ({} > {})", pair.pair, amount_precision, min);
                return FilterResult::fail(&format!("precision_too_low:{}", amount_precision));
            }
        }

        FilterResult::pass()
    }
}

// =========================================================================
// Price Filter
// =========================================================================

/// PriceFilter - Filter pairs by price range
/// Removes pairs that are too expensive or too cheap
pub struct PriceFilter {
    low_price_ratio: Option<f64>,
    max_price: Option<Decimal>,
    min_price: Option<Decimal>,
}

impl PriceFilter {
    pub fn new(low_price_ratio: Option<f64>, max_price: Option<Decimal>, min_price: Option<Decimal>) -> Self {
        Self { low_price_ratio, max_price, min_price }
    }

    pub fn filter(&self, pair: &PairData) -> FilterResult {
        if pair.price == Decimal::ZERO {
            return FilterResult::fail("zero_price");
        }

        // Check maximum price
        if let Some(max) = self.max_price {
            if pair.price > max {
                debug!("Pair {} price {} exceeds maximum {}", pair.pair, pair.price, max);
                return FilterResult::fail(&format!("price_too_high:{}", pair.price));
            }
        }

        // Check minimum price
        if let Some(min) = self.min_price {
            if pair.price < min {
                debug!("Pair {} price {} below minimum {}", pair.pair, pair.price, min);
                return FilterResult::fail(&format!("price_too_low:{}", pair.price));
            }
        }

        // Check low price ratio (price should not be too low compared to stake currency)
        if let Some(ratio) = self.low_price_ratio {
            if ratio > 0.0 {
                let price_f64: f64 = pair.price.try_into().unwrap_or(f64::MAX);
                if price_f64 < ratio {
                    debug!("Pair {} price {} is below low price ratio {}", pair.pair, price_f64, ratio);
                    return FilterResult::fail(&format!("low_price_ratio:{}", price_f64));
                }
            }
        }

        FilterResult::pass()
    }
}

// =========================================================================
// Spread Filter
// =========================================================================

/// SpreadFilter - Filter pairs by bid/ask spread
/// Removes pairs with spreads that are too wide
pub struct SpreadFilter {
    max_spread_ratio: f64,
}

impl SpreadFilter {
    pub fn new(max_spread_ratio: f64) -> Self {
        Self { max_spread_ratio }
    }

    pub fn filter(&self, pair: &PairData) -> FilterResult {
        if pair.bid == Decimal::ZERO || pair.ask == Decimal::ZERO {
            return FilterResult::fail("zero_bid_ask");
        }

        let spread = if pair.bid > Decimal::ZERO {
            ((pair.ask - pair.bid) / pair.bid) * Decimal::from(100)
        } else {
            Decimal::from(100)
        };

        let spread_f64: f64 = spread.try_into().unwrap_or(f64::MAX);

        if spread_f64 > self.max_spread_ratio {
            debug!("Pair {} spread {:.4}% exceeds maximum {:.4}%", pair.pair, spread_f64, self.max_spread_ratio);
            return FilterResult::fail(&format!("spread_too_wide:{:.4}", spread_f64));
        }

        FilterResult::pass()
    }
}

// =========================================================================
// Performance Filter
// =========================================================================

/// PerformanceFilter - Filter pairs by recent performance
/// Removes worst performing pairs or keeps only best performers
pub struct PerformanceFilter {
    use_performance: bool,
    min_profit: Option<f64>,
    max_profit: Option<f64>,
    lookback_days: i64,
}

impl PerformanceFilter {
    pub fn new(
        use_performance: bool,
        min_profit: Option<f64>,
        max_profit: Option<f64>,
        lookback_days: i64,
    ) -> Self {
        Self {
            use_performance,
            min_profit,
            max_profit,
            lookback_days,
        }
    }

    pub fn filter(
        &self,
        pair: &PairData,
        performance_data: &HashMap<String, f64>,
    ) -> FilterResult {
        if !self.use_performance {
            return FilterResult::pass();
        }

        let profit = match performance_data.get(&pair.pair) {
            Some(p) => *p,
            None => return FilterResult::pass(), // No performance data, allow
        };

        if let Some(min) = self.min_profit {
            if profit < min {
                debug!("Pair {} performance {:.2}% below minimum {:.2}%", pair.pair, profit, min);
                return FilterResult::fail(&format!("performance_too_low:{:.2}", profit));
            }
        }

        if let Some(max) = self.max_profit {
            if profit > max {
                debug!("Pair {} performance {:.2}% above maximum {:.2}%", pair.pair, profit, max);
                return FilterResult::fail(&format!("performance_too_high:{:.2}", profit));
            }
        }

        FilterResult::pass()
    }

    /// Filter and sort pairs by performance, returning only top N
    pub fn filter_and_rank(
        &self,
        pairs: Vec<PairData>,
        performance_data: &HashMap<String, f64>,
        top_n: usize,
    ) -> Vec<PairData> {
        if !self.use_performance || pairs.is_empty() {
            return pairs;
        }

        let mut scored: Vec<(PairData, f64)> = pairs
            .into_iter()
            .map(|p| {
                let score = performance_data.get(&p.pair).copied().unwrap_or(0.0);
                (p, score)
            })
            .collect();

        // Sort by performance (descending)
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        // Take top N
        scored
            .into_iter()
            .take(top_n)
            .map(|(p, _)| p)
            .collect()
    }
}

// =========================================================================
// Shuffle Filter
// =========================================================================

/// ShuffleFilter - Randomize pair order
/// Prevents the bot from always trading the same pairs first
pub struct ShuffleFilter {
    seed: Option<u64>,
}

impl ShuffleFilter {
    pub fn new(seed: Option<u64>) -> Self {
        Self { seed }
    }

    pub fn shuffle(&self, pairs: &mut Vec<String>) {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        if pairs.len() <= 1 {
            return;
        }

        let mut rng = if let Some(s) = self.seed {
            SimpleRng::new(s)
        } else {
            SimpleRng::from_entropy()
        };

        // Fisher-Yates shuffle
        for i in (1..pairs.len()).rev() {
            let j = rng.next() as usize % (i + 1);
            pairs.swap(i, j);
        }

        info!("Pairs shuffled - {} pairs randomized", pairs.len());
    }
}

/// Simple random number generator for shuffling
struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn from_entropy() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        Self::new(seed)
    }

    fn next(&mut self) -> u64 {
        // Simple LCG
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.state
    }
}

// =========================================================================
// Offset Filter
// =========================================================================

/// OffsetFilter - Skip first N pairs from the list
/// Useful when combined with other filters to skip top performers
pub struct OffsetFilter {
    offset: usize,
}

impl OffsetFilter {
    pub fn new(offset: usize) -> Self {
        Self { offset }
    }

    pub fn filter(&self, pairs: Vec<PairData>) -> Vec<PairData> {
        if self.offset >= pairs.len() {
            warn!("Offset ({}) >= number of pairs ({})", self.offset, pairs.len());
            return vec![];
        }
        pairs.into_iter().skip(self.offset).collect()
    }
}

// =========================================================================
// Delist Filter
// =========================================================================

/// DelistFilter - Remove pairs that are being delisted
/// Uses exchange delisting announcements to filter out doomed pairs
pub struct DelistFilter {
    delisted_pairs: Vec<String>,
}

impl DelistFilter {
    pub fn new(delisted_pairs: Vec<String>) -> Self {
        Self { delisted_pairs }
    }

    pub fn filter(&self, pair: &PairData) -> FilterResult {
        // Check if pair is in delisting list
        if self.delisted_pairs.iter().any(|d| d == &pair.pair) {
            debug!("Pair {} is being delisted - removing", pair.pair);
            return FilterResult::fail("delisted");
        }

        // Check for common delisting patterns
        if pair.pair.contains("BULL") || pair.pair.contains("BEAR") {
            debug!("Pair {} contains BULL/BEAR - potentially delisted", pair.pair);
            return FilterResult::fail("bull_bear_delisting");
        }

        FilterResult::pass()
    }

    /// Update delisted pairs list
    pub fn update_delisted_pairs(&mut self, pairs: Vec<String>) {
        self.delisted_pairs = pairs;
    }
}

#[async_trait::async_trait]
impl crate::plugins::pairlist_impl::IPairList for DelistFilter {
    fn name(&self) -> &str {
        "DelistFilter"
    }

    fn short_desc(&self) -> String {
        format!("Filter out {} delisted pairs", self.delisted_pairs.len())
    }

    fn is_pairlist_generator(&self) -> bool {
        false
    }

    fn needs_tickers(&self) -> bool {
        false
    }

    fn supports_backtesting(&self) -> crate::plugins::pairlist_impl::SupportsBacktesting {
        crate::plugins::pairlist_impl::SupportsBacktesting::Yes
    }

    async fn gen_pairlist(&self, _tickers: &crate::plugins::pairlist_impl::Tickers) -> crate::errors::Result<Vec<String>> {
        Err(crate::errors::ZuoyouError::Internal(
            "DelistFilter is not a pairlist generator".to_string()
        ))
    }

    async fn filter_pairlist(&self, pairlist: Vec<String>, _tickers: &crate::plugins::pairlist_impl::Tickers) -> crate::errors::Result<Vec<String>> {
        let filtered: Vec<String> = pairlist.into_iter()
            .filter(|p| !self.delisted_pairs.iter().any(|d| d == p))
            .filter(|p| !p.contains("BULL") && !p.contains("BEAR"))
            .collect();
        debug!("DelistFilter: filtered {} pairs -> {} pairs", pairlist.len(), filtered.len());
        Ok(filtered)
    }
}

// =========================================================================
// Full Trades Filter
// =========================================================================

/// FullTradesFilter - Remove pairs that have reached max trades
/// Prevents opening new positions on pairs that already have maximum open trades
pub struct FullTradesFilter {
    max_trades_per_pair: usize,
}

impl FullTradesFilter {
    pub fn new(max_trades_per_pair: usize) -> Self {
        Self { max_trades_per_pair }
    }

    pub fn filter(
        &self,
        pair: &PairData,
        open_trades_count: &HashMap<String, usize>,
    ) -> FilterResult {
        let count = open_trades_count.get(&pair.pair).copied().unwrap_or(0);

        if count >= self.max_trades_per_pair {
            debug!(
                "Pair {} has {} open trades (max: {}) - skipping",
                pair.pair, count, self.max_trades_per_pair
            );
            return FilterResult::fail(&format!("max_trades_reached:{}", count));
        }

        FilterResult::pass()
    }
}

// =========================================================================
// Volume Pair Filter (Extended)
// =========================================================================

/// Extended volume filter with multiple volume-based criteria
pub struct VolumeFilter {
    min_volume: Option<Decimal>,
    max_volume: Option<Decimal>,
    volume_period: String, // "24h", "7d", etc.
    refresh_period: i64,   // seconds between volume refresh
}

impl VolumeFilter {
    pub fn new(
        min_volume: Option<Decimal>,
        max_volume: Option<Decimal>,
        volume_period: String,
        refresh_period: i64,
    ) -> Self {
        Self {
            min_volume,
            max_volume,
            volume_period,
            refresh_period,
        }
    }

    pub fn filter(&self, pair: &PairData) -> FilterResult {
        let volume = match self.volume_period.as_str() {
            "24h" => pair.volume,
            "7d" => pair.volume * Decimal::from(7),
            _ => pair.volume,
        };

        if let Some(min) = self.min_volume {
            if volume < min {
                debug!(
                    "Pair {} volume {} below minimum {} ({})",
                    pair.pair, volume, min, self.volume_period
                );
                return FilterResult::fail(&format!("volume_too_low:{}", volume));
            }
        }

        if let Some(max) = self.max_volume {
            if volume > max {
                debug!(
                    "Pair {} volume {} above maximum {} ({})",
                    pair.pair, volume, max, self.volume_period
                );
                return FilterResult::fail(&format!("volume_too_high:{}", volume));
            }
        }

        FilterResult::pass()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    fn make_pair(name: &str, price: Decimal, volume: Decimal, spread: f64) -> PairData {
        PairData {
            pair: name.to_string(),
            volume,
            price,
            price_change_24h: 0.0,
            volume_change_24h: 0.0,
            spread,
            age_days: 365,
            market_cap: None,
            quote_volume: volume,
            bid: price,
            ask: price * (dec!(1) + Decimal::try_from(spread).unwrap_or(Decimal::ZERO) / Decimal::from(100)),
        }
    }

    #[test]
    fn test_spread_filter() {
        let filter = SpreadFilter::new(1.0); // Max 1% spread

        let tight = make_pair("BTC/USDT", dec!(50000), dec!(1000), 0.001);
        let wide = make_pair("SCAM/USDT", dec!(0.001), dec!(10), 2.5);

        assert!(filter.filter(&tight).passed);
        assert!(!filter.filter(&wide).passed);
    }

    #[test]
    fn test_price_filter() {
        let filter = PriceFilter::new(None, Some(dec!(100000)), Some(dec!(0.0001)));

        let normal = make_pair("BTC/USDT", dec!(50000), dec!(1000), 0.001);
        let expensive = make_pair("EXP/USDT", dec!(200000), dec!(10), 0.001);
        let cheap = make_pair("CHEAP/USDT", dec!(0.00001), dec!(10), 0.001);

        assert!(filter.filter(&normal).passed);
        assert!(!filter.filter(&expensive).passed);
        assert!(!filter.filter(&cheap).passed);
    }

    #[test]
    fn test_offset_filter() {
        let filter = OffsetFilter::new(2);
        let pairs = vec![
            make_pair("A", dec!(1), dec!(100), 0.001),
            make_pair("B", dec!(2), dec!(200), 0.001),
            make_pair("C", dec!(3), dec!(300), 0.001),
            make_pair("D", dec!(4), dec!(400), 0.001),
        ];

        let filtered = filter.filter(pairs);
        assert_eq!(filtered.len(), 2);
        assert_eq!(filtered[0].pair, "C");
        assert_eq!(filtered[1].pair, "D");
    }

    #[test]
    fn test_delist_filter() {
        let filter = DelistFilter::new(vec!["SCAM/USDT".to_string()]);

        let good = make_pair("BTC/USDT", dec!(50000), dec!(1000), 0.001);
        let bad = make_pair("SCAM/USDT", dec!(0.001), dec!(10), 0.001);

        assert!(filter.filter(&good).passed);
        assert!(!filter.filter(&bad).passed);
        assert_eq!(filter.filter(&bad).reason, Some("delisted".to_string()));
    }

    #[test]
    fn test_shuffle_filter() {
        let filter = ShuffleFilter::new(42);
        let mut pairs = vec![
            "A".to_string(),
            "B".to_string(),
            "C".to_string(),
            "D".to_string(),
            "E".to_string(),
        ];
        let original = pairs.clone();

        filter.shuffle(&mut pairs);

        // Should have same elements but potentially different order
        assert_eq!(pairs.len(), original.len());
        pairs.sort();
        assert_eq!(pairs, original);
    }
}
