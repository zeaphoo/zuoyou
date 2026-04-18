/// StoplossGuard - mirrors freqtrade's StoplossGuard exactly
/// Locks trading when too many stoploss exits happen in a lookback window
use super::interface::{IProtection, ProtectionReturn};
use crate::errors::Result;
use crate::persistence::models::Trade;
use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use tracing::warn;

pub struct StoplossGuard {
    /// Stop duration in minutes
    pub stop_duration: i64,
    /// Number of stoploss trades to trigger protection
    pub trade_limit: usize,
    /// Lookback period in minutes
    pub lookback_period: i64,
    /// Required profit to not trigger (negative = any loss triggers)
    pub required_profit: f64,
    /// Apply per-pair (true) or globally (false)
    pub only_per_pair: bool,
    /// Apply to both sides or only one
    pub only_per_side: bool,
}

impl StoplossGuard {
    pub fn new(stop_duration: i64, trade_limit: usize, lookback_period: i64) -> Self {
        Self {
            stop_duration,
            trade_limit,
            lookback_period,
            required_profit: 0.0,
            only_per_pair: false,
            only_per_side: false,
        }
    }

    fn count_stoploss_trades<'a>(
        &self,
        trades: impl Iterator<Item = &'a Trade>,
        current_time: DateTime<Utc>,
    ) -> usize {
        let cutoff = current_time - Duration::minutes(self.lookback_period);
        trades
            .filter(|t| !t.is_open)
            .filter(|t| {
                t.close_timestamp
                    .is_some_and(|ct| ct >= cutoff && ct <= current_time)
            })
            .filter(|t| {
                t.exit_reason.as_deref()
                    .is_some_and(|r| r.contains("stop_loss") || r.contains("stoploss"))
            })
            .filter(|t| {
                t.close_profit
                    .is_none_or(|p| p.to_f64().is_none_or(|pf| pf < self.required_profit))
            })
            .count()
    }
}

impl IProtection for StoplossGuard {
    fn name(&self) -> &str { "StoplossGuard" }

    fn short_desc(&self) -> String {
        format!("StoplossGuard - {} stoploss trades in {}min → lock {}min",
                self.trade_limit, self.lookback_period, self.stop_duration)
    }

    fn global_stop(
        &self,
        current_time: DateTime<Utc>,
        trades: &[Trade],
    ) -> Result<Option<ProtectionReturn>> {
        if self.only_per_pair {
            return Ok(None);
        }
        let count = self.count_stoploss_trades(trades.iter(), current_time);
        if count >= self.trade_limit {
            let until = self.calculate_lock_end_time(current_time, self.stop_duration);
            warn!("StoplossGuard: {} stoploss trades in {}min - global lock until {}",
                  count, self.lookback_period, until);
            return Ok(Some(ProtectionReturn::new(
                true, until,
                format!("StoplossGuard: {} stoploss trades in {}min", count, self.lookback_period),
            )));
        }
        Ok(None)
    }

    fn stop_per_pair(
        &self,
        pair: &str,
        current_time: DateTime<Utc>,
        trades: &[Trade],
    ) -> Result<Option<ProtectionReturn>> {
        let pair_trades: Vec<&Trade> = trades.iter().filter(|t| t.pair == pair).collect();
        let count = self.count_stoploss_trades(pair_trades.into_iter(), current_time);
        if count >= self.trade_limit {
            let until = self.calculate_lock_end_time(current_time, self.stop_duration);
            warn!("StoplossGuard: {} stoploss trades for {} in {}min - pair lock until {}",
                  count, pair, self.lookback_period, until);
            return Ok(Some(ProtectionReturn::new(
                true, until,
                format!("StoplossGuard: {} stoploss trades in {}min", count, self.lookback_period),
            )));
        }
        Ok(None)
    }
}

// Helper
trait ToF64 { fn to_f64(&self) -> Option<f64>; }
impl ToF64 for Decimal {
    fn to_f64(&self) -> Option<f64> { (*self).try_into().ok() }
}
