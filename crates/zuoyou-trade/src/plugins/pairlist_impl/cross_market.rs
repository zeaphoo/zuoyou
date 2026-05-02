/// CrossMarket PairList - mirrors Freqtrade's CrossMarketPairList
use crate::errors::Result;
use crate::plugins::pairlist::ipairlist::IPairList;
use tracing::{debug, info};

/// CrossMarket PairList configuration
#[derive(Debug, Clone)]
pub struct CrossMarketConfig {
    pub quote_currency: String,
    pub base_currency: Option<String>,
    pub number_assets: usize,
    pub refresh_period: u64,
}

impl Default for CrossMarketConfig {
    fn default() -> Self {
        Self {
            quote_currency: "USDT".to_string(),
            base_currency: None,
            number_assets: 30,
            refresh_period: 3600,
        }
    }
}

/// CrossMarket PairList - generates pairs from multiple markets
pub struct CrossMarketPairList {
    config: CrossMarketConfig,
}

impl CrossMarketPairList {
    pub fn new(config: CrossMarketConfig) -> Self {
        Self { config }
    }
}

impl IPairList for CrossMarketPairList {
    fn name(&self) -> &str {
        "CrossMarketPairList"
    }

    fn filter_pairlist(&self, pairlist: &[String], _tickers: &std::collections::HashMap<String, serde_json::Value>) -> Result<Vec<String>> {
        debug!("CrossMarketPairList: filtering {} pairs for {}", pairlist.len(), self.config.quote_currency);

        let filtered: Vec<String> = pairlist.iter()
            .filter(|p| p.ends_with(&format!("/{}", self.config.quote_currency)))
            .cloned()
            .take(self.config.number_assets)
            .collect();

        info!("CrossMarketPairList: filtered {} -> {} pairs", pairlist.len(), filtered.len());
        Ok(filtered)
    }
}
