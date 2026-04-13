/// Additional pair list filters
/// Mirrors freqtrade's filter implementations
use super::interface::{IPairList, SupportsBacktesting, Tickers};
use crate::errors::{Result, ZuoyouError};
use tracing::{debug, info};

/// PriceFilter - filters pairs by price
/// Mirrors freqtrade's PriceFilter
pub struct PriceFilter {
    low_price_ratio: f64,
    min_price: f64,
    max_price: f64,
    max_value: f64,
    enabled: bool,
}

impl PriceFilter {
    pub fn new(
        low_price_ratio: f64,
        min_price: f64,
        max_price: f64,
        max_value: f64,
    ) -> Result<Self> {
        if low_price_ratio < 0.0 {
            return Err(ZuoyouError::Config(
                "PriceFilter requires low_price_ratio to be >= 0".to_string()
            ));
        }
        if min_price < 0.0 {
            return Err(ZuoyouError::Config(
                "PriceFilter requires min_price to be >= 0".to_string()
            ));
        }
        if max_price < 0.0 {
            return Err(ZuoyouError::Config(
                "PriceFilter requires max_price to be >= 0".to_string()
            ));
        }
        if max_value < 0.0 {
            return Err(ZuoyouError::Config(
                "PriceFilter requires max_value to be >= 0".to_string()
            ));
        }
        
        let enabled = low_price_ratio > 0.0 
            || min_price > 0.0 
            || max_price > 0.0 
            || max_value > 0.0;
        
        Ok(Self {
            low_price_ratio,
            min_price,
            max_price,
            max_value,
            enabled,
        })
    }
}

#[async_trait::async_trait]
impl IPairList for PriceFilter {
    fn name(&self) -> &str {
        "PriceFilter"
    }

    fn short_desc(&self) -> String {
        if !self.enabled {
            return "PriceFilter - No price filters configured.".to_string();
        }
        
        let mut active_filters = Vec::new();
        if self.low_price_ratio != 0.0 {
            active_filters.push(format!("below {:.1}%", self.low_price_ratio * 100.0));
        }
        if self.min_price != 0.0 {
            active_filters.push(format!("below {:.8f}", self.min_price));
        }
        if self.max_price != 0.0 {
            active_filters.push(format!("above {:.8f}", self.max_price));
        }
        if self.max_value != 0.0 {
            active_filters.push(format!("Value above {:.8f}", self.max_value));
        }
        
        format!("PriceFilter - Filtering pairs priced {}.", active_filters.join(" or "))
    }

    fn needs_tickers(&self) -> bool {
        true
    }

    fn supports_backtesting(&self) -> SupportsBacktesting {
        SupportsBacktesting::Biased
    }

    async fn filter_pairlist(&self, pairlist: Vec<String>, tickers: &Tickers) -> Result<Vec<String>> {
        if !self.enabled {
            return Ok(pairlist);
        }
        
        let mut filtered = Vec::new();
        
        for pair in pairlist {
            if let Some(ticker) = tickers.get(&pair) {
                let last_price = ticker.last.unwrap_or(0.0);
                
                // Check low price ratio
                if self.low_price_ratio > 0.0 && last_price > 0.0 {
                    let price_unit_ratio = 1.0 / last_price;
                    if price_unit_ratio > self.low_price_ratio {
                        debug!("PriceFilter: Removed {} - low price ratio {:.4} > {:.4}", 
                               pair, price_unit_ratio, self.low_price_ratio);
                        continue;
                    }
                }
                
                // Check min price
                if self.min_price > 0.0 && last_price < self.min_price {
                    debug!("PriceFilter: Removed {} - price {:.8f} < min {:.8f}", 
                           pair, last_price, self.min_price);
                    continue;
                }
                
                // Check max price
                if self.max_price > 0.0 && last_price > self.max_price {
                    debug!("PriceFilter: Removed {} - price {:.8f} > max {:.8f}", 
                           pair, last_price, self.max_price);
                    continue;
                }
                
                // Check max value (price * volume)
                if self.max_value > 0.0 {
                    let volume = ticker.base_volume.unwrap_or(0.0);
                    let value = last_price * volume;
                    if value > self.max_value {
                        debug!("PriceFilter: Removed {} - value {:.2} > max {:.2}", 
                               pair, value, self.max_value);
                        continue;
                    }
                }
                
                filtered.push(pair);
            } else {
                debug!("PriceFilter: Removed {} - no ticker data", pair);
            }
        }
        
        info!("PriceFilter: {} -> {} pairs", filtered.len() + (pairlist.len() - filtered.len()), filtered.len());
        Ok(filtered)
    }
}

/// SpreadFilter - filters pairs by spread
/// Mirrors freqtrade's SpreadFilter
pub struct SpreadFilter {
    max_spread_ratio: f64,
}

impl SpreadFilter {
    pub fn new(max_spread_ratio: f64) -> Result<Self> {
        if max_spread_ratio <= 0.0 || max_spread_ratio >= 1.0 {
            return Err(ZuoyouError::Config(
                "SpreadFilter requires max_spread_ratio to be between 0 and 1".to_string()
            ));
        }
        
        Ok(Self {
            max_spread_ratio,
        })
    }
}

#[async_trait::async_trait]
impl IPairList for SpreadFilter {
    fn name(&self) -> &str {
        "SpreadFilter"
    }

    fn short_desc(&self) -> String {
        format!("SpreadFilter - Filtering pairs with spread > {:.2}%.", 
                self.max_spread_ratio * 100.0)
    }

    fn needs_tickers(&self) -> bool {
        true
    }

    fn supports_backtesting(&self) -> SupportsBacktesting {
        SupportsBacktesting::Biased
    }

    async fn filter_pairlist(&self, pairlist: Vec<String>, tickers: &Tickers) -> Result<Vec<String>> {
        let mut filtered = Vec::new();
        
        for pair in pairlist {
            if let Some(ticker) = tickers.get(&pair) {
                let bid = ticker.bid.unwrap_or(0.0);
                let ask = ticker.ask.unwrap_or(0.0);
                
                if bid > 0.0 && ask > 0.0 {
                    let spread_ratio = (ask - bid) / ask;
                    
                    if spread_ratio > self.max_spread_ratio {
                        debug!("SpreadFilter: Removed {} - spread {:.4} > max {:.4}", 
                               pair, spread_ratio, self.max_spread_ratio);
                        continue;
                    }
                    
                    filtered.push(pair);
                } else {
                    debug!("SpreadFilter: Removed {} - no bid/ask data", pair);
                }
            } else {
                debug!("SpreadFilter: Removed {} - no ticker data", pair);
            }
        }
        
        info!("SpreadFilter: {} -> {} pairs", filtered.len() + (pairlist.len() - filtered.len()), filtered.len());
        Ok(filtered)
    }
}

/// ShuffleFilter - randomizes pairlist order
/// Mirrors freqtrade's ShuffleFilter
pub struct ShuffleFilter {
    seed: Option<u64>,
    shuffle_frequency: ShuffleFrequency,
}

#[derive(Debug, Clone)]
pub enum ShuffleFrequency {
    Candle,
    Iteration,
}

impl ShuffleFilter {
    pub fn new(seed: Option<u64>, shuffle_frequency: ShuffleFrequency) -> Self {
        Self {
            seed,
            shuffle_frequency,
        }
    }
}

#[async_trait::async_trait]
impl IPairList for ShuffleFilter {
    fn name(&self) -> &str {
        "ShuffleFilter"
    }

    fn short_desc(&self) -> String {
        let freq_str = match self.shuffle_frequency {
            ShuffleFrequency::Candle => "candle",
            ShuffleFrequency::Iteration => "iteration",
        };
        
        let mut desc = format!("ShuffleFilter - Shuffling pairs every {}", freq_str);
        if let Some(seed) = self.seed {
            desc.push_str(&format!(", seed = {}.", seed));
        } else {
            desc.push('.');
        }
        desc
    }

    fn supports_backtesting(&self) -> SupportsBacktesting {
        SupportsBacktesting::Yes
    }

    async fn filter_pairlist(&self, mut pairlist: Vec<String>, _tickers: &Tickers) -> Result<Vec<String>> {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        
        // Create seeded random if seed is provided
        if let Some(seed) = self.seed {
            // Use seed to shuffle deterministically
            let mut hasher = DefaultHasher::new();
            seed.hash(&mut hasher);
            let seed_value = hasher.finish();
            
            // Simple seeded shuffle
            pairlist.sort_by(|a, b| {
                let mut h1 = DefaultHasher::new();
                let mut h2 = DefaultHasher::new();
                format!("{}{}", a, seed_value).hash(&mut h1);
                format!("{}{}", b, seed_value).hash(&mut h2);
                h1.finish().cmp(&h2.finish())
            });
        } else {
            // Use random shuffle (non-deterministic)
            use std::time::{SystemTime, UNIX_EPOCH};
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            
            pairlist.sort_by(|a, b| {
                let mut h1 = DefaultHasher::new();
                let mut h2 = DefaultHasher::new();
                format!("{}{}", a, timestamp).hash(&mut h1);
                format!("{}{}", b, timestamp).hash(&mut h2);
                h1.finish().cmp(&h2.finish())
            });
        }
        
        debug!("ShuffleFilter: Shuffled {} pairs", pairlist.len());
        Ok(pairlist)
    }
}
