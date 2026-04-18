/// VolumePairList - mirrors freqtrade's VolumePairList exactly
/// Generates pairlist sorted by quoteVolume (or other sort key)
/// Input: tickers from exchange
/// Output: top N pairs by volume, filtered by min_value
use super::interface::{IPairList, SupportsBacktesting, Tickers};
use crate::errors::Result;
use async_trait::async_trait;
use tracing::info;

pub struct VolumePairList {
    /// Number of pairs to return
    pub number_assets: usize,
    /// Sort key: "quoteVolume" (default), "baseVolume", "bidVolume", "askVolume"
    pub sort_key: String,
    /// Minimum 24h volume in stake currency
    pub min_value: f64,
    /// Stake currency (e.g. "USDT")
    pub stake_currency: String,
    /// Refresh period in seconds
    pub refresh_period: u64,
}

impl VolumePairList {
    pub fn new(number_assets: usize, stake_currency: String) -> Self {
        Self {
            number_assets,
            sort_key: "quoteVolume".to_string(),
            min_value: 0.0,
            stake_currency,
            refresh_period: 1800,
        }
    }
}

#[async_trait]
impl IPairList for VolumePairList {
    fn name(&self) -> &str { "VolumePairList" }

    fn short_desc(&self) -> String {
        format!("VolumePairList - top {} pairs by {}", self.number_assets, self.sort_key)
    }

    fn is_pairlist_generator(&self) -> bool { true }

    fn needs_tickers(&self) -> bool { true }

    fn supports_backtesting(&self) -> SupportsBacktesting { SupportsBacktesting::Biased }

    async fn gen_pairlist(&self, tickers: &Tickers) -> Result<Vec<String>> {
        // Filter to stake currency pairs only
        let mut pairs_with_volume: Vec<(String, f64)> = tickers.iter()
            .filter(|(pair, _)| pair.ends_with(&format!("/{}", self.stake_currency)))
            .filter_map(|(pair, ticker)| {
                let vol = match self.sort_key.as_str() {
                    "quoteVolume" => ticker.quote_volume,
                    "baseVolume"  => ticker.base_volume,
                    _             => ticker.quote_volume,
                };
                vol.map(|v| (pair.clone(), v))
            })
            .filter(|(_, vol)| *vol >= self.min_value)
            .collect();

        // Sort descending by volume
        pairs_with_volume.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        let result: Vec<String> = pairs_with_volume.into_iter()
            .take(self.number_assets)
            .map(|(p, _)| p)
            .collect();

        info!("VolumePairList: generated {} pairs", result.len());
        Ok(result)
    }

    async fn filter_pairlist(&self, pairlist: Vec<String>, tickers: &Tickers) -> Result<Vec<String>> {
        // As a filter: remove pairs below min_value
        let filtered: Vec<String> = pairlist.into_iter()
            .filter(|pair| {
                if let Some(ticker) = tickers.get(pair) {
                    let vol = match self.sort_key.as_str() {
                        "quoteVolume" => ticker.quote_volume,
                        "baseVolume"  => ticker.base_volume,
                        _             => ticker.quote_volume,
                    };
                    vol.is_some_and(|v| v >= self.min_value)
                } else {
                    false
                }
            })
            .collect();
        Ok(filtered)
    }
}
