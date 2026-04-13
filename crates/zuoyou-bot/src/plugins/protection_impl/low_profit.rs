/// LowProfitPairs - mirrors freqtrade's LowProfitPairs exactly
/// Locks pairs that have low profit over a lookback window
use super::interface::{IProtection, ProtectionReturn};
use crate::errors::Result;
use crate::persistence::models::Trade;
use chrono::{DateTime, Duration, Utc};
use tracing::debug;

pub struct LowProfitPairs {
    pub stop_duration: i64,
    pub trade_limit: usize,
    pub lookback_period: i64,
    pub required_profit: f64,
}

impl LowProfitPairs {
    pub fn new(stop_duration: i64, trade_limit: usize, lookback_period: i64, required_profit: f64) -> Self {
        Self { stop_duration, trade_limit, lookback_period, required_profit }
    }
}

impl IProtection for LowProfitPairs {
    fn name(&self) -> &str { "LowProfitPairs" }

    fn short_desc(&self) -> String {
        format!("LowProfitPairs - required_profit={:.2}% over {}min",
                self.required_profit * 100.0, self.lookback_period)
    }

    fn global_stop(
        &self,
        _current_time: DateTime<Utc>,
        _trades: &[Trade],
    ) -> Result<Option<ProtectionReturn>> {
        Ok(None)
    }

    fn stop_per_pair(
        &self,
        pair: &str,
        current_time: DateTime<Utc>,
        trades: &[Trade],
    ) -> Result<Option<ProtectionReturn>> {
        let cutoff = current_time - Duration::minutes(self.lookback_period);

        let recent: Vec<&Trade> = trades.iter()
            .filter(|t| t.pair == pair && !t.is_open)
            .filter(|t| t.close_timestamp.is_some_and(|ct| ct >= cutoff))
            .collect();

        if recent.len() < self.trade_limit {
            return Ok(None);
        }

        let total_profit: f64 = recent.iter()
            .filter_map(|t| t.close_profit)
            .filter_map(|p| {
                let f: std::result::Result<f64, _> = p.try_into();
                f.ok()
            })
            .sum();

        if total_profit < self.required_profit {
            let until = self.calculate_lock_end_time(current_time, self.stop_duration);
            debug!("LowProfitPairs: {} profit={:.4} < required={:.4} - lock until {}",
                   pair, total_profit, self.required_profit, until);
            return Ok(Some(ProtectionReturn::new(
                true, until,
                format!("LowProfitPairs: profit {:.4} < {:.4}", total_profit, self.required_profit),
            )));
        }
        Ok(None)
    }
}
