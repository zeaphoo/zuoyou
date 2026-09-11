/// MarketCap PairList - mirrors Freqtrade's MarketCapPairList
use crate::errors::Result;
use crate::plugins::pairlist::ipairlist::IPairList;
use tracing::{debug, info};

/// MarketCap PairList configuration
#[derive(Debug, Clone)]
pub struct MarketCapConfig {
    pub number_assets: usize,
    pub max_value: Option<f64>,
    pub min_value: Option<f64>,
    pub category: Option<String>,
    pub refresh_period: u64,
}

impl Default for MarketCapConfig {
    fn default() -> Self {
        Self {
            number_assets: 30,
            max_value: None,
            min_value: None,
            category: None,
            refresh_period: 3600,
        }
    }
}

/// MarketCap PairList - filters pairs by market capitalization
pub struct MarketCapPairList {
    config: MarketCapConfig,
}

impl MarketCapPairList {
    pub fn new(config: MarketCapConfig) -> Self {
        Self { config }
    }

    pub fn from_number(number: usize) -> Self {
        Self {
            config: MarketCapConfig {
                number_assets: number,
                ..Default::default()
            },
        }
    }
}

impl IPairList for MarketCapPairList {
    fn name(&self) -> &str {
        "MarketCapPairList"
    }

    fn filter_pairlist(&self, pairlist: &[String], _tickers: &std::collections::HashMap<String, serde_json::Value>) -> Result<Vec<String>> {
        debug!("MarketCapPairList: filtering {} pairs, keeping top {}", pairlist.len(), self.config.number_assets);
        
        // In production, would fetch market cap data from CoinGecko or similar API
        // For now, filter by pair format and limit to number_assets
        let mut filtered: Vec<String> = pairlist.iter()
            .filter(|p| {
                // Filter out pairs with unusual formats
                let parts: Vec<&str> = p.split('/').collect();
                parts.len() == 2 && !parts[0].is_empty() && !parts[1].is_empty()
            })
            .cloned()
            .collect();

        // Sort alphabetically as baseline (would sort by market cap in production)
        filtered.sort();
        filtered.truncate(self.config.number_assets);

        info!("MarketCapPairList: filtered {} -> {} pairs", pairlist.len(), filtered.len());
        Ok(filtered)
    }
}
