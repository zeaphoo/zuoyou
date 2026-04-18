/// Funding Rate data support for futures trading
/// Manages and analyzes funding rate history and predictions
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, warn};

/// Funding rate entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundingRateEntry {
    /// Trading pair symbol
    pub symbol: String,
    /// Funding rate (percentage)
    pub funding_rate: Decimal,
    /// Mark price
    pub mark_price: Decimal,
    /// Timestamp (milliseconds)
    pub timestamp: i64,
    /// Funding datetime
    pub datetime: String,
    /// Next funding time
    pub next_funding_time: Option<i64>,
}

/// Funding rate analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundingRateAnalysis {
    pub symbol: String,
    /// Current funding rate
    pub current_rate: Decimal,
    /// Average funding rate (last 24h)
    pub avg_rate_24h: Decimal,
    /// Average funding rate (last 7d)
    pub avg_rate_7d: Decimal,
    /// Maximum funding rate (last 24h)
    pub max_rate_24h: Decimal,
    /// Minimum funding rate (last 24h)
    pub min_rate_24h: Decimal,
    /// Funding rate volatility
    pub volatility: Decimal,
    /// Annualized funding rate
    pub annualized_rate: Decimal,
    /// Total funding cost for holding 1 day
    pub daily_cost_pct: Decimal,
    /// Total funding cost for holding 1 year
    pub yearly_cost_pct: Decimal,
    /// Number of samples
    pub sample_count: usize,
}

/// Funding rate prediction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundingRatePrediction {
    pub symbol: String,
    /// Predicted next funding rate
    pub predicted_rate: Decimal,
    /// Confidence level (0-1)
    pub confidence: f64,
    /// Prediction timestamp
    pub predicted_time: i64,
    /// Basis: predicted - current
    pub basis: Decimal,
}

/// Funding rate manager
pub struct FundingRateManager {
    /// Cached funding rates by symbol
    cached_rates: HashMap<String, Vec<FundingRateEntry>>,
    /// Cache timestamps
    last_updated: HashMap<String, i64>,
    /// Cache TTL in milliseconds (default 1 hour)
    cache_ttl_ms: i64,
}

impl FundingRateManager {
    /// Create new funding rate manager
    pub fn new(cache_ttl_secs: u64) -> Self {
        Self {
            cached_rates: HashMap::new(),
            last_updated: HashMap::new(),
            cache_ttl_ms: cache_ttl_secs as i64 * 1000,
        }
    }

    /// Cache funding rate history
    pub fn cache_rates(&mut self, symbol: &str, rates: Vec<FundingRateEntry>) {
        self.cached_rates.insert(symbol.to_string(), rates);
        self.last_updated.insert(
            symbol.to_string(),
            chrono::Utc::now().timestamp_millis(),
        );
        debug!(
            "Cached {} funding rate entries for {}",
            self.cached_rates.get(symbol).map(|v| v.len()).unwrap_or(0),
            symbol
        );
    }

    /// Get cached funding rates
    pub fn get_cached_rates(&self, symbol: &str) -> Option<&Vec<FundingRateEntry>> {
        if let Some(&last_update) = self.last_updated.get(symbol) {
            let now = chrono::Utc::now().timestamp_millis();
            if (now - last_update) < self.cache_ttl_ms {
                return self.cached_rates.get(symbol);
            } else {
                warn!("Funding rate cache expired for {}", symbol);
            }
        }
        None
    }

    /// Analyze funding rate history
    pub fn analyze_rates(rates: &[FundingRateEntry]) -> Option<FundingRateAnalysis> {
        if rates.is_empty() {
            return None;
        }

        let symbol = rates[0].symbol.clone();
        let current_rate = rates.last().map(|r| r.funding_rate).unwrap_or(Decimal::ZERO);

        // Sort by timestamp
        let mut sorted_rates = rates.to_vec();
        sorted_rates.sort_by_key(|r| r.timestamp);

        let now = chrono::Utc::now().timestamp_millis();
        let one_day_ms = 24 * 60 * 60 * 1000;
        let seven_days_ms = 7 * one_day_ms;

        // Filter rates for different periods
        let rates_24h: Vec<_> = sorted_rates
            .iter()
            .filter(|r| (now - r.timestamp) <= one_day_ms)
            .collect();

        let rates_7d: Vec<_> = sorted_rates
            .iter()
            .filter(|r| (now - r.timestamp) <= seven_days_ms)
            .collect();

        // Calculate 24h statistics
        let avg_rate_24h = if !rates_24h.is_empty() {
            let sum: Decimal = rates_24h.iter().map(|r| r.funding_rate).sum();
            sum / Decimal::from(rates_24h.len() as i64)
        } else {
            Decimal::ZERO
        };

        let max_rate_24h = rates_24h
            .iter()
            .map(|r| r.funding_rate)
            .max()
            .unwrap_or(Decimal::ZERO);

        let min_rate_24h = rates_24h
            .iter()
            .map(|r| r.funding_rate)
            .min()
            .unwrap_or(Decimal::ZERO);

        // Calculate 7d average
        let avg_rate_7d = if !rates_7d.is_empty() {
            let sum: Decimal = rates_7d.iter().map(|r| r.funding_rate).sum();
            sum / Decimal::from(rates_7d.len() as i64)
        } else {
            avg_rate_24h
        };

        // Calculate volatility (standard deviation)
        let volatility = if rates_24h.len() > 1 {
            let mean = avg_rate_24h;
            let variance: Decimal = rates_24h
                .iter()
                .map(|r| {
                    let diff = r.funding_rate - mean;
                    diff * diff
                })
                .sum::<Decimal>()
                / Decimal::from((rates_24h.len() - 1) as i64);
            
            // Approximate square root
            variance.sqrt()
        } else {
            Decimal::ZERO
        };

        // Annualized rate (assuming 3 funding payments per day)
        let funding_payments_per_day = Decimal::from(3);
        let annualized_rate = avg_rate_24h * funding_payments_per_day * Decimal::from(365);

        // Daily and yearly cost percentages
        let daily_cost_pct = avg_rate_24h * funding_payments_per_day;
        let yearly_cost_pct = daily_cost_pct * Decimal::from(365);

        Some(FundingRateAnalysis {
            symbol,
            current_rate,
            avg_rate_24h,
            avg_rate_7d,
            max_rate_24h,
            min_rate_24h,
            volatility,
            annualized_rate,
            daily_cost_pct,
            yearly_cost_pct,
            sample_count: rates.len(),
        })
    }

    /// Predict next funding rate (simple moving average)
    pub fn predict_next_rate(rates: &[FundingRateEntry], window: usize) -> Option<FundingRatePrediction> {
        if rates.is_empty() {
            return None;
        }

        let symbol = rates[0].symbol.clone();
        let current_rate = rates.last().map(|r| r.funding_rate).unwrap_or(Decimal::ZERO);

        // Get last N rates
        let recent_rates: Vec<_> = rates.iter().rev().take(window).collect();
        
        if recent_rates.is_empty() {
            return None;
        }

        // Simple moving average prediction
        let sum: Decimal = recent_rates.iter().map(|r| r.funding_rate).sum();
        let predicted_rate = sum / Decimal::from(recent_rates.len() as i64);

        // Calculate confidence based on volatility
        let mean = predicted_rate;
        let variance: Decimal = recent_rates
            .iter()
            .map(|r| {
                let diff = r.funding_rate - mean;
                diff * diff
            })
            .sum::<Decimal>()
            / Decimal::from(recent_rates.len() as i64);

        // Lower volatility = higher confidence
        let confidence = if variance > Decimal::ZERO {
            let volatility = variance.sqrt();
            let vol_f: f64 = volatility.try_into().unwrap_or(1.0);
            (1.0 / (1.0 + vol_f * 100.0)).clamp(0.0, 1.0)
        } else {
            1.0
        };

        // Next funding time (typically every 8 hours)
        let now = chrono::Utc::now().timestamp_millis();
        let eight_hours_ms = 8 * 60 * 60 * 1000;
        let next_funding_time = ((now / eight_hours_ms) + 1) * eight_hours_ms;

        let basis = predicted_rate - current_rate;

        Some(FundingRatePrediction {
            symbol,
            predicted_rate,
            confidence,
            predicted_time: next_funding_time,
            basis,
        })
    }

    /// Calculate funding cost for a position
    pub fn calculate_funding_cost(
        position_size: Decimal,
        funding_rate: Decimal,
        holding_periods: usize,
    ) -> Decimal {
        // Funding cost = position_size * funding_rate * number_of_periods
        position_size * funding_rate * Decimal::from(holding_periods as i64)
    }

    /// Get funding rates for multiple symbols
    pub fn get_all_rates(&self) -> HashMap<String, &Vec<FundingRateEntry>> {
        self.cached_rates.iter().map(|(k, v)| (k.clone(), v)).collect()
    }

    /// Filter rates by time range
    pub fn filter_by_time(
        rates: &[FundingRateEntry],
        since: Option<i64>,
        until: Option<i64>,
    ) -> Vec<FundingRateEntry> {
        rates
            .iter()
            .filter(|r| {
                let after_since = since.map(|s| r.timestamp >= s).unwrap_or(true);
                let before_until = until.map(|u| r.timestamp <= u).unwrap_or(true);
                after_since && before_until
            })
            .cloned()
            .collect()
    }

    /// Get latest funding rate for symbol
    pub fn get_latest_rate(&self, symbol: &str) -> Option<Decimal> {
        self.cached_rates
            .get(symbol)
            .and_then(|rates| rates.last())
            .map(|r| r.funding_rate)
    }

    /// Compare funding rates across symbols
    pub fn compare_rates(symbols_rates: &HashMap<String, Decimal>) -> Vec<(String, Decimal)> {
        let mut sorted: Vec<_> = symbols_rates.iter().map(|(k, v)| (k.clone(), *v)).collect();
        sorted.sort_by(|a, b| b.1.cmp(&a.1)); // Sort by rate descending
        sorted
    }

    /// Find symbols with extreme funding rates
    pub fn find_extreme_rates(
        rates: &HashMap<String, Decimal>,
        threshold: Decimal,
    ) -> (Vec<String>, Vec<String>) {
        let mut high_rates = Vec::new();
        let mut low_rates = Vec::new();

        for (symbol, rate) in rates {
            if *rate >= threshold {
                high_rates.push(symbol.clone());
            } else if *rate <= -threshold {
                low_rates.push(symbol.clone());
            }
        }

        (high_rates, low_rates)
    }

    /// Clear cache
    pub fn clear_cache(&mut self) {
        self.cached_rates.clear();
        self.last_updated.clear();
        debug!("Cleared funding rate cache");
    }

    /// Get cache stats
    pub fn cache_stats(&self) -> usize {
        self.cached_rates.len()
    }
}

/// Helper extension for Decimal square root approximation
trait DecimalSqrt {
    fn sqrt(&self) -> Self;
}

impl DecimalSqrt for Decimal {
    fn sqrt(&self) -> Self {
        if *self <= Decimal::ZERO {
            return Decimal::ZERO;
        }

        let x_f: f64 = (*self).try_into().unwrap_or(0.0);
        let sqrt_f = x_f.sqrt();
        Decimal::try_from(sqrt_f).unwrap_or(Decimal::ZERO)
    }
}
