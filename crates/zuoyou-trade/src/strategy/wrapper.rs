/// Strategy wrapper - mirrors Freqtrade's strategy_wrapper
use crate::errors::Result;
use crate::strategy::interface::IStrategy;
use std::sync::Arc;
use tracing::{debug, warn};

/// Wrapper around strategy to add validation and error handling
pub struct StrategyWrapper {
    strategy: Arc<dyn IStrategy>,
}

impl StrategyWrapper {
    pub fn new(strategy: Arc<dyn IStrategy>) -> Self {
        Self { strategy }
    }

    /// Execute populate_indicators with error handling
    pub fn populate_indicators(&self, dataframe: &mut Vec<crate::exchange::types::OHLCV>) -> Result<()> {
        match self.strategy.populate_indicators(dataframe) {
            Ok(_) => Ok(()),
            Err(e) => {
                warn!("Strategy populate_indicators failed: {}", e);
                Err(e)
            }
        }
    }

    /// Execute populate_entry_trend with error handling
    pub fn populate_entry_trend(&self, dataframe: &mut Vec<crate::exchange::types::OHLCV>) -> Result<()> {
        match self.strategy.populate_entry_trend(dataframe) {
            Ok(_) => Ok(()),
            Err(e) => {
                warn!("Strategy populate_entry_trend failed: {}", e);
                Err(e)
            }
        }
    }

    /// Execute populate_exit_trend with error handling
    pub fn populate_exit_trend(&self, dataframe: &mut Vec<crate::exchange::types::OHLCV>) -> Result<()> {
        match self.strategy.populate_exit_trend(dataframe) {
            Ok(_) => Ok(()),
            Err(e) => {
                warn!("Strategy populate_exit_trend failed: {}", e);
                Err(e)
            }
        }
    }

    /// Get the underlying strategy
    pub fn strategy(&self) -> &dyn IStrategy {
        self.strategy.as_ref()
    }
}
