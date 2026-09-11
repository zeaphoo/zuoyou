/// Producer PairList - mirrors Freqtrade's ProducerPairList
use crate::errors::Result;
use crate::plugins::pairlist::ipairlist::IPairList;
use tracing::{debug, info};

/// Producer PairList configuration
#[derive(Debug, Clone)]
pub struct ProducerConfig {
    pub producer_name: String,
    pub number_assets: usize,
    pub refresh_period: u64,
}

impl Default for ProducerConfig {
    fn default() -> Self {
        Self {
            producer_name: "default".to_string(),
            number_assets: 30,
            refresh_period: 300,
        }
    }
}

/// Producer PairList - receives pairs from a producer bot
pub struct ProducerPairList {
    config: ProducerConfig,
}

impl ProducerPairList {
    pub fn new(config: ProducerConfig) -> Self {
        Self { config }
    }
}

impl IPairList for ProducerPairList {
    fn name(&self) -> &str {
        "ProducerPairList"
    }

    fn filter_pairlist(&self, pairlist: &[String], _tickers: &std::collections::HashMap<String, serde_json::Value>) -> Result<Vec<String>> {
        debug!("ProducerPairList: using {} pairs from producer {}", pairlist.len(), self.config.producer_name);
        Ok(pairlist.iter().take(self.config.number_assets).cloned().collect())
    }
}
