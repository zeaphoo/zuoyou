/// Strategy validation - mirrors Freqtrade's strategy_validation
use crate::errors::{Result, ZuoyouError};
use crate::strategy::interface::IStrategy;
use tracing::warn;

/// Validate strategy configuration
pub fn validate_strategy(strategy: &dyn IStrategy) -> Result<()> {
    // Validate strategy name
    if strategy.name().is_empty() {
        return Err(ZuoyouError::Strategy("Strategy name cannot be empty".to_string()));
    }

    // Validate timeframe
    let tf = strategy.timeframe();
    if tf.is_empty() {
        warn!("Strategy has no timeframe set");
    }

    // Validate minimal ROI
    let roi = strategy.minimal_roi();
    if roi.is_empty() {
        warn!("Strategy has no minimal ROI configured");
    }

    // Validate stoploss
    if strategy.stoploss() == 0.0 {
        warn!("Strategy has no stoploss configured");
    }

    Ok(())
}

/// Validate strategy interface implementation
pub fn validate_interface(strategy: &dyn IStrategy) -> Result<()> {
    // Check required methods are implemented
    let _ = strategy.name();
    let _ = strategy.timeframe();
    let _ = strategy.minimal_roi();
    let _ = strategy.stoploss();
    Ok(())
}
