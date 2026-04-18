/// StaticPairList - mirrors freqtrade's StaticPairList exactly
/// Input: config whitelist
/// Output: whitelist as-is (filtered by blacklist)
/// Supports backtesting: Yes
use super::interface::{IPairList, SupportsBacktesting, Tickers};
use crate::errors::Result;
use async_trait::async_trait;
use tracing::debug;

pub struct StaticPairList {
    pub whitelist: Vec<String>,
    pub allow_inactive: bool,
}

impl StaticPairList {
    pub fn new(whitelist: Vec<String>, allow_inactive: bool) -> Self {
        Self { whitelist, allow_inactive }
    }
}

#[async_trait]
impl IPairList for StaticPairList {
    fn name(&self) -> &str { "StaticPairList" }

    fn short_desc(&self) -> String {
        format!("StaticPairList - {} pairs", self.whitelist.len())
    }

    fn is_pairlist_generator(&self) -> bool { true }

    fn supports_backtesting(&self) -> SupportsBacktesting { SupportsBacktesting::Yes }

    async fn gen_pairlist(&self, _tickers: &Tickers) -> Result<Vec<String>> {
        debug!("StaticPairList: returning {} pairs", self.whitelist.len());
        Ok(self.whitelist.clone())
    }

    async fn filter_pairlist(&self, pairlist: Vec<String>, _tickers: &Tickers) -> Result<Vec<String>> {
        // As a filter, keep only pairs that are in the whitelist
        let filtered: Vec<String> = pairlist.into_iter()
            .filter(|p| self.whitelist.contains(p))
            .collect();
        Ok(filtered)
    }
}
