/// CooldownPeriod - mirrors freqtrade's CooldownPeriod exactly
/// After a trade closes, lock that pair for stop_duration minutes
use super::interface::{IProtection, ProtectionReturn};
use crate::errors::Result;
use crate::persistence::models::Trade;
use chrono::{DateTime, Duration, Utc};
use tracing::debug;

pub struct CooldownPeriod {
    pub stop_duration: i64,
}

impl CooldownPeriod {
    pub fn new(stop_duration: i64) -> Self {
        Self { stop_duration }
    }
}

impl IProtection for CooldownPeriod {
    fn name(&self) -> &str { "CooldownPeriod" }

    fn short_desc(&self) -> String {
        format!("CooldownPeriod - {}min after each trade", self.stop_duration)
    }

    fn global_stop(
        &self,
        _current_time: DateTime<Utc>,
        _trades: &[Trade],
    ) -> Result<Option<ProtectionReturn>> {
        // CooldownPeriod is per-pair only
        Ok(None)
    }

    fn stop_per_pair(
        &self,
        pair: &str,
        current_time: DateTime<Utc>,
        trades: &[Trade],
    ) -> Result<Option<ProtectionReturn>> {
        // Find the most recently closed trade for this pair
        let last_close = trades.iter()
            .filter(|t| t.pair == pair && !t.is_open)
            .filter_map(|t| t.close_timestamp)
            .max();

        if let Some(close_time) = last_close {
            let unlock_time = close_time + Duration::minutes(self.stop_duration);
            if current_time < unlock_time {
                debug!("CooldownPeriod: {} locked until {}", pair, unlock_time);
                return Ok(Some(ProtectionReturn::new(
                    true,
                    unlock_time,
                    format!("CooldownPeriod: {}min cooldown after trade", self.stop_duration),
                )));
            }
        }
        Ok(None)
    }
}
