/// IPairList - Pairlist plugin interface
/// Mirrors freqtrade's IPairList exactly
use crate::errors::Result;
use crate::exchange::types::TickerF64;
use std::collections::HashMap;
use async_trait::async_trait;

pub type Tickers = HashMap<String, TickerF64>;

/// Whether a pairlist handler supports backtesting
#[derive(Debug, Clone, PartialEq)]
pub enum SupportsBacktesting {
    Yes,
    No,
    NoAction,
    Biased,
}

#[async_trait]
pub trait IPairList: Send + Sync {
    /// Name of this handler
    fn name(&self) -> &str;

    /// Short description for startup messages
    fn short_desc(&self) -> String;

    /// Whether this handler is a generator (can be first in chain)
    fn is_pairlist_generator(&self) -> bool {
        false
    }

    /// Whether this handler needs ticker data
    fn needs_tickers(&self) -> bool {
        false
    }

    /// Backtesting support
    fn supports_backtesting(&self) -> SupportsBacktesting {
        SupportsBacktesting::No
    }

    /// Generate the initial pairlist (only generators implement this)
    async fn gen_pairlist(&self, _tickers: &Tickers) -> Result<Vec<String>> {
        Err(crate::errors::ZuoyouError::Internal(
            format!("{} is not a pairlist generator", self.name())
        ))
    }

    /// Filter/sort the pairlist
    async fn filter_pairlist(&self, pairlist: Vec<String>, tickers: &Tickers) -> Result<Vec<String>>;
}
