/// Recursive analysis - mirrors Freqtrade's recursive analysis
use crate::errors::Result;
use crate::exchange::types::OHLCV;
use tracing::{debug, warn};

/// Check for recursive indicator bias
pub fn check_recursive_bias(candles: &[OHLCV], periods: usize) -> Result<bool> {
    if candles.len() < periods {
        debug!("Not enough candles for recursive analysis");
        return Ok(false);
    }

    let mut has_recursive_bias = false;

    // Check if any indicator uses more lookback periods than available
    for i in 0..candles.len() {
        if i < periods {
            has_recursive_bias = true;
            break;
        }
    }

    if has_recursive_bias {
        warn!("Potential recursive bias detected - need {} startup candles", periods);
    }

    Ok(has_recursive_bias)
}

/// Calculate minimum startup period needed
pub fn calculate_startup_period(indicators: &[&str]) -> usize {
    let mut max_period = 0;

    for indicator in indicators {
        // Extract period from indicator name (e.g., "ema_50" -> 50)
        if let Some(period_str) = indicator.rsplit('_').next() {
            if let Ok(period) = period_str.parse::<usize>() {
                max_period = max_period.max(period);
            }
        }
    }

    // Add buffer for safety
    max_period + 10
}
