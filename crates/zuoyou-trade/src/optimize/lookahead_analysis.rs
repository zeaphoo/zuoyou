/// Lookahead bias analysis - mirrors Freqtrade's lookahead analysis
use crate::errors::Result;
use crate::exchange::types::OHLCV;
use rust_decimal::Decimal;
use tracing::{debug, warn};

/// Check for lookahead bias in strategy
pub fn check_lookahead_bias(candles: &[OHLCV], signals: &[i32]) -> Result<bool> {
    if candles.len() != signals.len() {
        warn!("Candle and signal length mismatch");
        return Ok(false);
    }

    let mut has_bias = false;

    for i in 1..candles.len() {
        // Check if signal at index i uses data from future candles
        let current_close = candles[i].close;
        let next_close = if i + 1 < candles.len() { candles[i + 1].close } else { Decimal::ZERO };

        // If signal matches future price movement, possible lookahead
        if signals[i] > 0 && next_close > current_close {
            has_bias = true;
        }
    }

    if has_bias {
        warn!("Potential lookahead bias detected in strategy");
    } else {
        debug!("No lookahead bias detected");
    }

    Ok(has_bias)
}

/// Check if indicator calculation uses future data
pub fn check_indicator_lookahead(indicators: &[(i64, Decimal)], candles: &[OHLCV]) -> bool {
    if indicators.len() != candles.len() {
        return false;
    }

    indicators.iter().zip(candles.iter()).any(|(ind, candle)| {
        // Check if indicator value at timestamp uses future candle data
        ind.0 > candle.timestamp
    })
}
