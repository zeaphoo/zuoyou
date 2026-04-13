/// StopDuration - Protection that locks trading for a specified duration
/// 
/// Compatible with Freqtrade's stop_duration protection parameter

use crate::errors::Result;
use crate::plugins::protection::iprotection::{IProtection, ProtectionContext, ProtectionResult};
use chrono::{DateTime, Utc, Duration};

/// StopDuration protection
pub struct StopDuration {
    stop_duration: Duration,
    lock_reason: String,
}

impl StopDuration {
    /// Create new StopDuration protection
    pub fn new(stop_duration_minutes: i64) -> Self {
        Self {
            stop_duration: Duration::minutes(stop_duration_minutes),
            lock_reason: format!("Stop duration: {} minutes", stop_duration_minutes),
        }
    }
    
    /// Set custom lock reason
    pub fn with_reason(mut self, reason: impl Into<String>) -> Self {
        self.lock_reason = reason.into();
        self
    }
}

impl IProtection for StopDuration {
    fn name(&self) -> &str {
        "StopDuration"
    }
    
    fn description(&self) -> &str {
        "Locks trading for a specified duration"
    }
    
    fn check(&self, context: &ProtectionContext) -> Result<ProtectionResult> {
        // This is a passive protection - it doesn't check conditions
        // It just provides the lock duration when triggered by other protections
        Ok(ProtectionResult::NoAction)
    }
    
    fn get_lock_duration(&self) -> Duration {
        self.stop_duration
    }
    
    fn get_lock_reason(&self) -> &str {
        &self.lock_reason
    }
}

/// Lookback period configuration for protections
pub struct LookbackPeriod {
    pub period: Duration,
    pub trade_limit: usize,
}

impl LookbackPeriod {
    /// Create new lookback period
    pub fn new(period_minutes: i64, trade_limit: usize) -> Self {
        Self {
            period: Duration::minutes(period_minutes),
            trade_limit,
        }
    }
    
    /// Check if trade limit is exceeded within lookback period
    pub fn is_limit_exceeded(&self, trades: &[(DateTime<Utc>, f64)]) -> bool {
        let cutoff = Utc::now() - self.period;
        let recent_count = trades.iter()
            .filter(|(timestamp, _)| *timestamp >= cutoff)
            .count();
        
        recent_count >= self.trade_limit
    }
}

/// Global stop protection - stops all trading
pub struct GlobalStop {
    stop_duration: Duration,
    reason: String,
}

impl GlobalStop {
    /// Create new global stop
    pub fn new(stop_duration_minutes: i64) -> Self {
        Self {
            stop_duration: Duration::minutes(stop_duration_minutes),
            reason: "Global stop triggered".to_string(),
        }
    }
    
    /// Set reason
    pub fn with_reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = reason.into();
        self
    }
}

impl IProtection for GlobalStop {
    fn name(&self) -> &str {
        "GlobalStop"
    }
    
    fn description(&self) -> &str {
        "Stops all trading globally"
    }
    
    fn check(&self, _context: &ProtectionContext) -> Result<ProtectionResult> {
        // This is triggered externally, not by its own check
        Ok(ProtectionResult::NoAction)
    }
    
    fn get_lock_duration(&self) -> Duration {
        self.stop_duration
    }
    
    fn get_lock_reason(&self) -> &str {
        &self.reason
    }
    
    fn is_global(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stop_duration() {
        let protection = StopDuration::new(60);
        assert_eq!(protection.name(), "StopDuration");
        assert_eq!(protection.get_lock_duration(), Duration::minutes(60));
    }

    #[test]
    fn test_lookback_period() {
        let lookback = LookbackPeriod::new(60, 3);
        assert_eq!(lookback.trade_limit, 3);
    }

    #[test]
    fn test_global_stop() {
        let stop = GlobalStop::new(120);
        assert_eq!(stop.name(), "GlobalStop");
        assert!(stop.is_global());
    }
}
