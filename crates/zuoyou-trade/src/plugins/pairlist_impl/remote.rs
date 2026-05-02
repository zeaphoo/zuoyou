/// Remote PairList - mirrors Freqtrade's RemotePairList
use crate::errors::Result;
use crate::plugins::pairlist::ipairlist::IPairList;
use tracing::{debug, info, warn};

/// Remote PairList configuration
#[derive(Debug, Clone)]
pub struct RemoteConfig {
    pub api_url: String,
    pub number_assets: usize,
    pub refresh_period: u64,
    pub bearer_token: Option<String>,
}

impl Default for RemoteConfig {
    fn default() -> Self {
        Self {
            api_url: "http://localhost:8080/api/v1/pairlist".to_string(),
            number_assets: 30,
            refresh_period: 300,
            bearer_token: None,
        }
    }
}

/// Remote PairList - fetches pairlist from remote API
pub struct RemotePairList {
    config: RemoteConfig,
}

impl RemotePairList {
    pub fn new(config: RemoteConfig) -> Self {
        Self { config }
    }

    /// Fetch pairlist from remote API (stub implementation)
    pub async fn fetch_remote_pairlist(&self) -> Result<Vec<String>> {
        // In production, would make HTTP request to remote API
        warn!("Remote PairList: API call not implemented, returning empty list");
        Ok(vec![])
    }
}

impl IPairList for RemotePairList {
    fn name(&self) -> &str {
        "RemotePairList"
    }

    fn filter_pairlist(&self, pairlist: &[String], _tickers: &std::collections::HashMap<String, serde_json::Value>) -> Result<Vec<String>> {
        debug!("RemotePairList: filtering {} pairs from remote source", pairlist.len());
        Ok(pairlist.iter().take(self.config.number_assets).cloned().collect())
    }
}
