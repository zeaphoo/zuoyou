/// PercentChangePairList - Pairlist handler that sorts pairs by percentage change
/// 
/// Compatible with Freqtrade's PercentChangePairList

use crate::errors::{Result, ZuoyouError};
use crate::plugins::pairlist::ipairlist::{IPairList, PairListContext};

/// PercentChangePairList handler
pub struct PercentChangePairList {
    number_assets: usize,
    sort_key: SortKey,
    min_value: Option<f64>,
    max_value: Option<f64>,
}

#[derive(Debug, Clone, Copy)]
enum SortKey {
    PercentChange,
    Volume,
}

impl PercentChangePairList {
    /// Create new PercentChangePairList
    pub fn new(number_assets: usize) -> Self {
        Self {
            number_assets,
            sort_key: SortKey::PercentChange,
            min_value: None,
            max_value: None,
        }
    }
    
    /// Set sort key
    pub fn with_sort_key(mut self, key: &str) -> Result<Self> {
        self.sort_key = match key {
            "percentChange" | "percentage" => SortKey::PercentChange,
            "volume" => SortKey::Volume,
            _ => return Err(ZuoyouError::Configuration(
                format!("Invalid sort key: {}", key)
            )),
        };
        Ok(self)
    }
    
    /// Set min value filter
    pub fn with_min_value(mut self, min: f64) -> Self {
        self.min_value = Some(min);
        self
    }
    
    /// Set max value filter
    pub fn with_max_value(mut self, max: f64) -> Self {
        self.max_value = Some(max);
        self
    }
}

impl IPairList for PercentChangePairList {
    fn name(&self) -> &str {
        "PercentChangePairList"
    }
    
    fn description(&self) -> &str {
        "Sort pairs by percentage change"
    }
    
    fn generate(&self, context: &PairListContext) -> Result<Vec<String>> {
        let tickers = context.tickers.as_ref()
            .ok_or_else(|| ZuoyouError::Configuration(
                "PercentChangePairList requires tickers".to_string()
            ))?;
        
        let mut pairs: Vec<(String, f64)> = tickers
            .iter()
            .filter_map(|(pair, ticker)| {
                let value = match self.sort_key {
                    SortKey::PercentChange => ticker.percentage.unwrap_or(0.0),
                    SortKey::Volume => ticker.quote_volume.unwrap_or(0.0),
                };
                
                // Apply filters
                if let Some(min) = self.min_value {
                    if value < min {
                        return None;
                    }
                }
                
                if let Some(max) = self.max_value {
                    if value > max {
                        return None;
                    }
                }
                
                Some((pair.clone(), value))
            })
            .collect();
        
        // Sort by value (descending for percent change, descending for volume)
        pairs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        
        // Take top N
        let result: Vec<String> = pairs
            .into_iter()
            .take(self.number_assets)
            .map(|(pair, _)| pair)
            .collect();
        
        Ok(result)
    }
    
    fn filter_pairlist(&self, pairlist: Vec<String>, context: &PairListContext) -> Result<Vec<String>> {
        // Generate fresh list
        self.generate(context)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exchange::types::TickerF64;
    use std::collections::HashMap;

    #[test]
    fn test_percent_change_pairlist() {
        let handler = PercentChangePairList::new(10);
        assert_eq!(handler.name(), "PercentChangePairList");
    }
}
