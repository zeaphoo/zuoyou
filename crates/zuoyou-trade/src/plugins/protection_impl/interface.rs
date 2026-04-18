/// IProtection - Protection plugin interface
/// Mirrors freqtrade's IProtection exactly
use crate::errors::Result;
use crate::persistence::models::Trade;
use chrono::{DateTime, Duration, Utc};

/// Result of a protection check
#[derive(Debug, Clone)]
pub struct ProtectionReturn {
    pub lock: bool,
    pub until: DateTime<Utc>,
    pub reason: String,
}

impl ProtectionReturn {
    pub fn new(lock: bool, until: DateTime<Utc>, reason: impl Into<String>) -> Self {
        Self { lock, until, reason: reason.into() }
    }
}

pub trait IProtection: Send + Sync {
    fn name(&self) -> &str;

    fn short_desc(&self) -> String;

    /// Check if global trading should stop
    /// Returns Some(ProtectionReturn) if trading should be stopped
    fn global_stop(
        &self,
        current_time: DateTime<Utc>,
        trades: &[Trade],
    ) -> Result<Option<ProtectionReturn>>;

    /// Check if trading for a specific pair should stop
    fn stop_per_pair(
        &self,
        pair: &str,
        current_time: DateTime<Utc>,
        trades: &[Trade],
    ) -> Result<Option<ProtectionReturn>>;

    /// Calculate unlock time from now + stop_duration_candles * timeframe
    fn calculate_lock_end_time(
        &self,
        current_time: DateTime<Utc>,
        stop_duration_minutes: i64,
    ) -> DateTime<Utc> {
        current_time + Duration::minutes(stop_duration_minutes)
    }
}
