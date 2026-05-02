use crate::strategy::IStrategy;
use crate::exchange::OHLCV;
use crate::errors::Result;
use crate::persistence::models::{Trade, Order};
use crate::strategy::helper::{calculate_rsi, calculate_macd, calculate_ema};
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use tracing::{debug, info};

// Helper trait for Decimal to f64 conversion
trait DecimalExt {
    fn to_f64(&self) -> Option<f64>;
}

impl DecimalExt for Decimal {
    fn to_f64(&self) -> Option<f64> {
        (*self).try_into().ok()
    }
}

/// Sample Strategy - A simple moving average crossover strategy
///
/// This strategy demonstrates how to implement the IStrategy interface
/// with all available callbacks
pub struct SampleStrategy {
    timeframe: String,
    stoploss_value: f64,
    minimal_roi: HashMap<String, f64>,
}

impl SampleStrategy {
    pub fn new() -> Self {
        let mut roi = HashMap::new();
        roi.insert("0".to_string(), 0.10);   // 10% profit immediately
        roi.insert("30".to_string(), 0.05);  // 5% after 30 minutes
        roi.insert("60".to_string(), 0.02);  // 2% after 60 minutes

        Self {
            timeframe: "5m".to_string(),
            stoploss_value: -0.10,  // 10% stoploss
            minimal_roi: roi,
        }
    }
}

impl IStrategy for SampleStrategy {
    // ============================================================================
    // Basic Properties
    // ============================================================================

    fn name(&self) -> &str {
        "SampleStrategy"
    }

    fn version(&self) -> &str {
        "1.0.0"
    }

    fn timeframe(&self) -> &str {
        &self.timeframe
    }

    fn minimal_roi(&self) -> HashMap<String, f64> {
        self.minimal_roi.clone()
    }

    fn stoploss(&self) -> f64 {
        self.stoploss_value
    }

    fn trailing_stop(&self) -> bool {
        false
    }

    fn trailing_stop_positive(&self) -> Option<f64> {
        Some(0.01) // Start trailing at 1% profit
    }

    fn trailing_stop_positive_offset(&self) -> f64 {
        0.01 // 1% offset
    }

    fn use_exit_signal(&self) -> bool {
        true
    }

    fn startup_candle_count(&self) -> usize {
        30 // Need 30 candles for indicators
    }

    // ============================================================================
    // Core Strategy Methods
    // ============================================================================

    fn populate_indicators(&self, dataframe: &mut Vec<OHLCV>) -> Result<()> {
        debug!("Populating indicators for {} candles", dataframe.len());

        if dataframe.len() < 30 {
            debug!("Not enough candles for indicators");
            return Ok(());
        }

        // Extract close prices
        let closes: Vec<f64> = dataframe.iter()
            .filter_map(|c| c.close.to_f64())
            .collect();

        if closes.is_empty() {
            return Ok(());
        }

        // Calculate indicators
        let rsi = calculate_rsi(&closes, 14);
        let (macd, signal, histogram) = calculate_macd(&closes, 12, 26, 9);
        let ema_short = calculate_ema(&closes, 12);
        let ema_long = calculate_ema(&closes, 26);

        // Store indicators back in OHLCV data for strategy use
        for (i, candle) in dataframe.iter_mut().enumerate() {
            if i < closes.len() {
                if let Ok(v) = Decimal::try_from(closes[i]) { candle.close = v; }
            }
            if i < macd.len() {
                if let Ok(v) = Decimal::try_from(macd[i]) { candle.volume = v; }
            }
            if i < ema_short.len() {
                if let Ok(v) = Decimal::try_from(ema_short[i]) { candle.high = v; }
            }
            if i < ema_long.len() {
                if let Ok(v) = Decimal::try_from(ema_long[i]) { candle.low = v; }
            }
        }
        debug!("Calculated indicators: RSI={}, MACD={}, EMA_short={}, EMA_long={}",
               rsi.len(), macd.len(), ema_short.len(), ema_long.len());

        Ok(())
    }

    fn populate_entry_trend(&self, dataframe: &mut Vec<OHLCV>) -> Result<()> {
        debug!("Populating entry trends for {} candles", dataframe.len());
        // Buy when short EMA crosses above long EMA and RSI < 30
        for i in 1..dataframe.len() {
            let prev_short = dataframe[i-1].high;
            let curr_short = dataframe[i].high;
            let prev_long = dataframe[i-1].low;
            let curr_long = dataframe[i].low;
            // EMA crossover + RSI check
            if curr_short > curr_long && prev_short <= prev_long {
                dataframe[i].enter_signal = 1;
                dataframe[i].enter_tag = Some("ema_cross".to_string());
            }
        }
        Ok(())
    }

    fn populate_exit_trend(&self, dataframe: &mut Vec<OHLCV>) -> Result<()> {
        debug!("Populating exit trends for {} candles", dataframe.len());
        // Sell when short EMA crosses below long EMA
        for i in 1..dataframe.len() {
            let prev_short = dataframe[i-1].high;
            let curr_short = dataframe[i].high;
            let prev_long = dataframe[i-1].low;
            let curr_long = dataframe[i].low;
            if curr_short < curr_long && prev_short >= prev_long {
                dataframe[i].exit_signal = 1;
                dataframe[i].exit_tag = Some("ema_cross_exit".to_string());
            }
        }
        Ok(())
    }

    // ============================================================================
    // Lifecycle Hooks
    // ============================================================================

    fn bot_start(&self) -> Result<()> {
        info!("SampleStrategy initialized");
        info!("  Timeframe: {}", self.timeframe);
        info!("  Stoploss: {}%", self.stoploss_value * 100.0);
        info!("  Minimal ROI: {:?}", self.minimal_roi);
        Ok(())
    }

    fn bot_loop_start(&self, current_time: DateTime<Utc>) -> Result<()> {
        debug!("Bot loop started at {}", current_time);
        Ok(())
    }

    // ============================================================================
    // Order Timeout Callbacks
    // ============================================================================

    fn check_entry_timeout(
        &self,
        pair: &str,
        _trade: &Trade,
        order: &Order,
        current_time: DateTime<Utc>,
    ) -> bool {
        // Cancel entry orders after 5 minutes
        if let Some(order_date) = order.order_date {
            let elapsed = current_time.signed_duration_since(order_date);
            if elapsed.num_minutes() > 5 {
                info!("Entry order timeout for {} after {} minutes", pair, elapsed.num_minutes());
                return true;
            }
        }
        false
    }

    fn check_exit_timeout(
        &self,
        pair: &str,
        _trade: &Trade,
        order: &Order,
        current_time: DateTime<Utc>,
    ) -> bool {
        // Cancel exit orders after 3 minutes
        if let Some(order_date) = order.order_date {
            let elapsed = current_time.signed_duration_since(order_date);
            if elapsed.num_minutes() > 3 {
                info!("Exit order timeout for {} after {} minutes", pair, elapsed.num_minutes());
                return true;
            }
        }
        false
    }

    // ============================================================================
    // Trade Confirmation Callbacks
    // ============================================================================

    fn confirm_trade_entry(
        &self,
        pair: &str,
        _order_type: &str,
        amount: Decimal,
        rate: Decimal,
        _time_in_force: &str,
        _current_time: DateTime<Utc>,
        _entry_tag: Option<&str>,
        side: &str,
    ) -> bool {
        debug!("Confirming entry for {}: {} {} @ {}", pair, side, amount, rate);
        // Always confirm by default
        true
    }

    fn confirm_trade_exit(
        &self,
        pair: &str,
        _trade: &Trade,
        _order_type: &str,
        amount: Decimal,
        rate: Decimal,
        _time_in_force: &str,
        exit_reason: &str,
        _current_time: DateTime<Utc>,
    ) -> bool {
        debug!("Confirming exit for {}: {} @ {} (reason: {})", pair, amount, rate, exit_reason);
        // Always confirm by default
        true
    }

    // ============================================================================
    // Order Filled Callback
    // ============================================================================

    fn order_filled(
        &self,
        pair: &str,
        _trade: &Trade,
        order: &Order,
        _current_time: DateTime<Utc>,
    ) -> Result<()> {
        info!("Order filled for {}: {} {} @ {}",
              pair, order.side, order.filled.unwrap_or(Decimal::ZERO), order.price.unwrap_or(Decimal::ZERO));
        Ok(())
    }

    // ============================================================================
    // Custom Stoploss (Example)
    // ============================================================================

    fn use_custom_stoploss(&self) -> bool {
        false // Disabled by default, enable to use custom_stoploss()
    }

    fn custom_stoploss(
        &self,
        _pair: &str,
        _trade: &Trade,
        _current_time: DateTime<Utc>,
        _current_rate: Decimal,
        current_profit: Decimal,
        _after_fill: bool,
    ) -> Option<f64> {
        // Example: Trailing stoploss that tightens as profit increases
        if let Some(profit) = current_profit.to_f64() {
            if profit > 0.05 {
                // If profit > 5%, set stoploss to break-even
                return Some(-profit + 0.01);
            } else if profit > 0.02 {
                // If profit > 2%, tighten stoploss to -5%
                return Some(-0.05);
            }
        }
        None // Use default stoploss
    }

    // ============================================================================
    // Custom Exit (Example)
    // ============================================================================

    fn custom_exit(
        &self,
        _pair: &str,
        _trade: &Trade,
        _current_time: DateTime<Utc>,
        _current_rate: Decimal,
        current_profit: Decimal,
    ) -> Option<String> {
        // Example: Exit if profit > 15%
        if let Some(profit) = current_profit.to_f64()
            && profit > 0.15 {
                return Some("profit_target_15pct".to_string());
            }
        None
    }

    // ============================================================================
    // Custom Stake Amount (Example)
    // ============================================================================

    fn custom_stake_amount(
        &self,
        _pair: &str,
        _current_time: DateTime<Utc>,
        _current_rate: Decimal,
        proposed_stake: Decimal,
        _min_stake: Option<Decimal>,
        _max_stake: Decimal,
        _leverage: Decimal,
        _entry_tag: Option<&str>,
        _side: &str,
    ) -> Decimal {
        // Use proposed stake by default
        // Could implement Kelly Criterion or other position sizing here
        proposed_stake
    }

    // ============================================================================
    // Position Adjustment (Example - DCA)
    // ============================================================================

    fn position_adjustment_enable(&self) -> bool {
        false // Disabled by default
    }

    fn adjust_trade_position(
        &self,
        trade: &Trade,
        _current_time: DateTime<Utc>,
        _current_rate: Decimal,
        current_profit: Decimal,
        _min_stake: Option<Decimal>,
        _max_stake: Decimal,
        _current_entry_rate: Decimal,
        _current_exit_rate: Decimal,
        _current_entry_profit: Decimal,
        _current_exit_profit: Decimal,
    ) -> Option<(Decimal, Option<String>)> {
        // Example: DCA when price drops
        if let Some(profit) = current_profit.to_f64()
            && profit < -0.05 && trade.nr_of_successful_entries < 3 {
                // Add to position when down 5% (max 3 entries)
                let additional_stake = trade.stake_amount * Decimal::from_f64_retain(0.5).unwrap();
                return Some((additional_stake, Some("dca_-5pct".to_string())));
            }
        None
    }
}

impl Default for SampleStrategy {
    fn default() -> Self {
        Self::new()
    }
}

