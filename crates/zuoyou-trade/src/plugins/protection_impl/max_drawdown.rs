/// MaxDrawdown - mirrors freqtrade's MaxDrawdown protection exactly
/// Locks trading when portfolio drawdown exceeds threshold
use super::interface::{IProtection, ProtectionReturn};
use crate::errors::Result;
use crate::persistence::models::Trade;
use chrono::{DateTime, Duration, Utc};
use tracing::warn;

/// Drawdown calculation mode
#[derive(Debug, Clone)]
pub enum DrawdownMode {
    /// Percentage-based drawdown (default)
    Ratios,
    /// Absolute currency drawdown
    Currency,
    /// Relative to starting balance
    Absolute,
}

pub struct MaxDrawdown {
    pub stop_duration: i64,
    pub trade_limit: usize,
    pub lookback_period: i64,
    pub max_allowed_drawdown: f64,
    pub calculation_mode: DrawdownMode,
    pub starting_balance: f64,  // For absolute mode
}

impl MaxDrawdown {
    pub fn new(
        stop_duration: i64,
        trade_limit: usize,
        lookback_period: i64,
        max_allowed_drawdown: f64,
    ) -> Self {
        Self {
            stop_duration,
            trade_limit,
            lookback_period,
            max_allowed_drawdown,
            calculation_mode: DrawdownMode::Ratios,
            starting_balance: 0.0,
        }
    }
    
    pub fn with_mode(
        stop_duration: i64,
        trade_limit: usize,
        lookback_period: i64,
        max_allowed_drawdown: f64,
        calculation_mode: DrawdownMode,
        starting_balance: f64,
    ) -> Self {
        Self {
            stop_duration,
            trade_limit,
            lookback_period,
            max_allowed_drawdown,
            calculation_mode,
            starting_balance,
        }
    }

    /// Calculate drawdown using ratios mode (percentage-based)
    fn calculate_drawdown_ratios(trades: &[&Trade]) -> f64 {
        if trades.is_empty() { return 0.0; }
        let mut cumulative = 0.0f64;
        let mut peak = 0.0f64;
        let mut max_dd = 0.0f64;
        for t in trades {
            let profit = t.close_profit
                .and_then(|p| p.try_into().ok())
                .unwrap_or(0.0f64);
            cumulative += profit;
            if cumulative > peak { peak = cumulative; }
            let dd = if peak > 0.0 { (peak - cumulative) / peak } else { 0.0 };
            if dd > max_dd { max_dd = dd; }
        }
        max_dd
    }
    
    /// Calculate drawdown using currency mode (absolute value)
    fn calculate_drawdown_currency(trades: &[&Trade]) -> f64 {
        if trades.is_empty() { return 0.0; }
        let mut cumulative = 0.0f64;
        let mut peak = 0.0f64;
        let mut max_dd = 0.0f64;
        for t in trades {
            let profit_abs = t.close_profit_abs
                .and_then(|p| p.try_into().ok())
                .unwrap_or(0.0f64);
            cumulative += profit_abs;
            if cumulative > peak { peak = cumulative; }
            let dd = peak - cumulative;
            if dd > max_dd { max_dd = dd; }
        }
        max_dd
    }
    
    /// Calculate drawdown using absolute mode (relative to starting balance)
    fn calculate_drawdown_absolute(trades: &[&Trade], starting_balance: f64) -> f64 {
        if trades.is_empty() || starting_balance <= 0.0 { return 0.0; }
        let total_profit: f64 = trades.iter()
            .filter_map(|t| t.close_profit_abs.and_then(|p| f64::try_from(p).ok()))
            .sum();
        let current_value = starting_balance + total_profit;
        if current_value >= starting_balance {
            0.0
        } else {
            (starting_balance - current_value) / starting_balance
        }
    }
    
    /// Calculate drawdown using specified mode
    fn calculate_drawdown(&self, trades: &[&Trade]) -> f64 {
        match self.calculation_mode {
            DrawdownMode::Ratios => Self::calculate_drawdown_ratios(trades),
            DrawdownMode::Currency => Self::calculate_drawdown_currency(trades),
            DrawdownMode::Absolute => Self::calculate_drawdown_absolute(trades, self.starting_balance),
        }
    }
}

impl IProtection for MaxDrawdown {
    fn name(&self) -> &str { "MaxDrawdown" }

    fn short_desc(&self) -> String {
        let mode_str = match self.calculation_mode {
            DrawdownMode::Ratios => format!("{:.1}%", self.max_allowed_drawdown * 100.0),
            DrawdownMode::Currency => format!("{:.2} USDT", self.max_allowed_drawdown),
            DrawdownMode::Absolute => format!("{:.1}% of balance", self.max_allowed_drawdown * 100.0),
        };
        format!("MaxDrawdown - max_drawdown={} mode={:?} lock={}min",
                mode_str, self.calculation_mode, self.stop_duration)
    }

    fn global_stop(
        &self,
        current_time: DateTime<Utc>,
        trades: &[Trade],
    ) -> Result<Option<ProtectionReturn>> {
        let cutoff = current_time - Duration::minutes(self.lookback_period);
        let recent: Vec<&Trade> = trades.iter()
            .filter(|t| !t.is_open)
            .filter(|t| t.close_timestamp.is_some_and(|ct| ct >= cutoff))
            .collect();

        if recent.len() < self.trade_limit {
            return Ok(None);
        }

        let drawdown = self.calculate_drawdown(&recent);
        
        let exceeds_threshold = match self.calculation_mode {
            DrawdownMode::Ratios => drawdown >= self.max_allowed_drawdown,
            DrawdownMode::Currency => drawdown >= self.max_allowed_drawdown,
            DrawdownMode::Absolute => drawdown >= self.max_allowed_drawdown,
        };
        
        if exceeds_threshold {
            let until = self.calculate_lock_end_time(current_time, self.stop_duration);
            let dd_display = match self.calculation_mode {
                DrawdownMode::Ratios => format!("{:.2}%", drawdown * 100.0),
                DrawdownMode::Currency => format!("{:.2} USDT", drawdown),
                DrawdownMode::Absolute => format!("{:.2}%", drawdown * 100.0),
            };
            warn!("MaxDrawdown: {} drawdown exceeds threshold - global lock until {}",
                  dd_display, until);
            return Ok(Some(ProtectionReturn::new(
                true, until,
                format!("MaxDrawdown: {} drawdown", dd_display),
            )));
        }
        Ok(None)
    }

    fn stop_per_pair(
        &self,
        _pair: &str,
        _current_time: DateTime<Utc>,
        _trades: &[Trade],
    ) -> Result<Option<ProtectionReturn>> {
        // MaxDrawdown is global only
        Ok(None)
    }
}
