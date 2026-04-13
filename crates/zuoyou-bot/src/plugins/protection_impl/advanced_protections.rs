use crate::errors::Result;
use crate::plugins::protection::iprotection::{IProtection, ProtectionConfig, ProtectionEvent};
use tracing::debug;
use std::collections::HashMap;

/// Stoploss Guard - protects against consecutive stoploss hits
pub struct StoplossGuard {
    lookback_period: u64,
    stop_duration: u64,
    required_profit: f64,
    trade_limit: usize,
    history: Vec<StoplossEvent>,
    locked_until: HashMap<String, u64>,
}

#[derive(Debug, Clone)]
struct StoplossEvent {
    pair: String,
    timestamp: u64,
    profit: f64,
    is_stoploss: bool,
}

impl StoplossGuard {
    pub fn new(lookback_period: u64, stop_duration: u64, trade_limit: usize, required_profit: f64) -> Self {
        Self {
            lookback_period,
            stop_duration,
            trade_limit,
            required_profit,
            history: Vec::new(),
            locked_until: HashMap::new(),
        }
    }
    
    /// Record a trade
    pub fn record_trade(&mut self, pair: &str, profit: f64, is_stoploss: bool) {
        use std::time::{SystemTime, UNIX_EPOCH};
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        
        self.history.push(StoplossEvent {
            pair: pair.to_string(),
            timestamp,
            profit,
            is_stoploss,
        });
        
        debug!("StoplossGuard: Recorded trade for {} - profit: {}, stoploss: {}", 
               pair, profit, is_stoploss);
    }
}

#[async_trait::async_trait]
impl IProtection for StoplossGuard {
    fn name(&self) -> &str {
        "StoplossGuard"
    }
    
    fn is_pair_protected(&self, pair: &str, current_time: u64) -> bool {
        // Check if pair is locked
        if let Some(&until) = self.locked_until.get(pair) {
            if current_time < until {
                return true;
            }
        }
        
        // Count consecutive stoplosses in lookback period
        let start_time = current_time.saturating_sub(self.lookback_period);
        let recent_stoplosses: Vec<_> = self.history.iter()
            .filter(|e| e.timestamp >= start_time && e.pair == pair && e.is_stoploss)
            .collect();
        
        if recent_stoplosses.len() >= self.trade_limit {
            debug!("StoplossGuard: Pair {} protected ({} stoplosses in lookback period)", 
                   pair, recent_stoplosses.len());
            return true;
        }
        
        false
    }
    
    fn lock_pair(&mut self, pair: &str, until_time: u64, reason: Option<&str>) {
        debug!("StoplossGuard: Locking pair {} until {}", pair, until_time);
        self.locked_until.insert(pair.to_string(), until_time);
    }
    
    fn get_history(&self) -> &[ProtectionEvent] {
        // Return empty as we maintain our own history
        &[]
    }
    
    fn cleanup_expired(&mut self, current_time: u64) {
        // Clean old history
        let start_time = current_time.saturating_sub(self.lookback_period);
        self.history.retain(|e| e.timestamp >= start_time);
        
        // Clean expired locks
        self.locked_until.retain(|_, &mut until| until > current_time);
    }
    
    fn get_config(&self) -> ProtectionConfig {
        ProtectionConfig {
            method: "StoplossGuard".to_string(),
            lookback_period: Some(self.lookback_period),
            stop_duration: Some(self.stop_duration),
            extra: {
                let mut map = HashMap::new();
                map.insert("trade_limit".to_string(), serde_json::json!(self.trade_limit));
                map.insert("required_profit".to_string(), serde_json::json!(self.required_profit));
                map
            },
        }
    }
}

/// Max Drawdown protection
pub struct MaxDrawdownProtection {
    max_drawdown_pct: f64,
    lookback_period: u64,
    stop_duration: u64,
    is_locked: bool,
    locked_until: Option<u64>,
}

impl MaxDrawdownProtection {
    pub fn new(max_drawdown_pct: f64, lookback_period: u64, stop_duration: u64) -> Self {
        Self {
            max_drawdown_pct,
            lookback_period,
            stop_duration,
            is_locked: false,
            locked_until: None,
        }
    }
    
    /// Check if drawdown exceeded
    pub fn check_drawdown(&mut self, current_drawdown: f64) {
        if current_drawdown >= self.max_drawdown_pct {
            use std::time::{SystemTime, UNIX_EPOCH};
            let current_time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            
            self.is_locked = true;
            self.locked_until = Some(current_time + self.stop_duration);
            
            debug!("MaxDrawdownProtection: Drawdown {:.2}% exceeded, locking for {}s", 
                   current_drawdown, self.stop_duration);
        }
    }
}

#[async_trait::async_trait]
impl IProtection for MaxDrawdownProtection {
    fn name(&self) -> &str {
        "MaxDrawdownProtection"
    }
    
    fn is_pair_protected(&self, _pair: &str, current_time: u64) -> bool {
        if !self.is_locked {
            return false;
        }
        
        if let Some(until) = self.locked_until {
            current_time < until
        } else {
            false
        }
    }
    
    fn lock_pair(&mut self, pair: &str, until_time: u64, reason: Option<&str>) {
        debug!("MaxDrawdownProtection: Locking until {}", until_time);
        self.is_locked = true;
        self.locked_until = Some(until_time);
    }
    
    fn get_history(&self) -> &[ProtectionEvent] {
        &[]
    }
    
    fn cleanup_expired(&mut self, current_time: u64) {
        if let Some(until) = self.locked_until {
            if current_time >= until {
                self.is_locked = false;
                self.locked_until = None;
            }
        }
    }
    
    fn get_config(&self) -> ProtectionConfig {
        ProtectionConfig {
            method: "MaxDrawdownProtection".to_string(),
            lookback_period: Some(self.lookback_period),
            stop_duration: Some(self.stop_duration),
            extra: {
                let mut map = HashMap::new();
                map.insert("max_drawdown_pct".to_string(), serde_json::json!(self.max_drawdown_pct));
                map
            },
        }
    }
}

/// Low Profit Pairs protection
pub struct LowProfitPairs {
    lookback_period: u64,
    stop_duration: u64,
    min_profit: f64,
    trade_count_threshold: usize,
    pair_stats: HashMap<String, PairStats>,
}

#[derive(Debug)]
struct PairStats {
    total_profit: f64,
    trade_count: usize,
    last_trade_time: u64,
}

impl LowProfitPairs {
    pub fn new(lookback_period: u64, stop_duration: u64, min_profit: f64, trade_count_threshold: usize) -> Self {
        Self {
            lookback_period,
            stop_duration,
            min_profit,
            trade_count_threshold,
            pair_stats: HashMap::new(),
        }
    }
    
    /// Record trade profit
    pub fn record_trade(&mut self, pair: &str, profit: f64) {
        use std::time::{SystemTime, UNIX_EPOCH};
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        
        let stats = self.pair_stats.entry(pair.to_string())
            .or_insert(PairStats {
                total_profit: 0.0,
                trade_count: 0,
                last_trade_time: current_time,
            });
        
        stats.total_profit += profit;
        stats.trade_count += 1;
        stats.last_trade_time = current_time;
    }
}

#[async_trait::async_trait]
impl IProtection for LowProfitPairs {
    fn name(&self) -> &str {
        "LowProfitPairs"
    }
    
    fn is_pair_protected(&self, pair: &str, current_time: u64) -> bool {
        if let Some(stats) = self.pair_stats.get(pair) {
            // Check if within lookback period
            if current_time - stats.last_trade_time > self.lookback_period {
                return false;
            }
            
            // Check if trade count meets threshold
            if stats.trade_count < self.trade_count_threshold {
                return false;
            }
            
            // Check average profit
            let avg_profit = stats.total_profit / stats.trade_count as f64;
            if avg_profit < self.min_profit {
                debug!("LowProfitPairs: Pair {} protected (avg profit: {:.2}%)", 
                       pair, avg_profit);
                return true;
            }
        }
        
        false
    }
    
    fn lock_pair(&mut self, pair: &str, until_time: u64, reason: Option<&str>) {
        debug!("LowProfitPairs: Locking pair {}", pair);
    }
    
    fn get_history(&self) -> &[ProtectionEvent] {
        &[]
    }
    
    fn cleanup_expired(&mut self, current_time: u64) {
        // Clean old stats
        self.pair_stats.retain(|_, stats| {
            current_time - stats.last_trade_time <= self.lookback_period
        });
    }
    
    fn get_config(&self) -> ProtectionConfig {
        ProtectionConfig {
            method: "LowProfitPairs".to_string(),
            lookback_period: Some(self.lookback_period),
            stop_duration: Some(self.stop_duration),
            extra: {
                let mut map = HashMap::new();
                map.insert("min_profit".to_string(), serde_json::json!(self.min_profit));
                map.insert("trade_count_threshold".to_string(), serde_json::json!(self.trade_count_threshold));
                map
            },
        }
    }
}

/// Advanced cooldown with reason-based duration
/// Different reasons trigger different cooldown durations
pub struct AdvancedCooldown {
    /// Cooldown duration for stoploss (seconds)
    stoploss_cooldown: u64,
    /// Cooldown duration for low profit (seconds)
    low_profit_cooldown: u64,
    /// Cooldown duration for drawdown (seconds)
    drawdown_cooldown: u64,
    /// Reason-based lock tracking
    reason_locks: HashMap<String, (u64, String)>,  // pair -> (until_time, reason)
    /// Lock history
    history: Vec<ProtectionEvent>,
}

impl AdvancedCooldown {
    pub fn new(
        stoploss_cooldown: u64,
        low_profit_cooldown: u64,
        drawdown_cooldown: u64,
    ) -> Self {
        Self {
            stoploss_cooldown,
            low_profit_cooldown,
            drawdown_cooldown,
            reason_locks: HashMap::new(),
            history: Vec::new(),
        }
    }
    
    /// Lock pair with specific reason
    pub fn lock_with_reason(&mut self, pair: &str, reason: &str) {
        use std::time::{SystemTime, UNIX_EPOCH};
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        
        // Determine cooldown duration based on reason
        let duration = if reason.contains("stoploss") {
            self.stoploss_cooldown
        } else if reason.contains("profit") || reason.contains("loss") {
            self.low_profit_cooldown
        } else if reason.contains("drawdown") {
            self.drawdown_cooldown
        } else {
            self.stoploss_cooldown  // default
        };
        
        let until_time = current_time + duration;
        
        debug!(
            "AdvancedCooldown: Locking {} for {} seconds (reason: {})",
            pair, duration, reason
        );
        
        self.reason_locks.insert(pair.to_string(), (until_time, reason.to_string()));
        
        // Record in history
        self.history.push(ProtectionEvent {
            pair: pair.to_string(),
            lock_time: current_time,
            unlock_time: until_time,
            reason: reason.to_string(),
            protection_type: "AdvancedCooldown".to_string(),
        });
    }
}

#[async_trait::async_trait]
impl IProtection for AdvancedCooldown {
    fn name(&self) -> &str {
        "AdvancedCooldown"
    }
    
    fn is_pair_protected(&self, pair: &str, current_time: u64) -> bool {
        if let Some(&(until, _)) = self.reason_locks.get(pair) {
            if current_time < until {
                debug!("AdvancedCooldown: Pair {} protected (reason-based lock active)", pair);
                return true;
            }
        }
        false
    }
    
    fn lock_pair(&mut self, pair: &str, until_time: u64, reason: Option<&str>) {
        let reason_str = reason.unwrap_or("manual").to_string();
        debug!("AdvancedCooldown: Locking pair {} until {} ({})", pair, until_time, reason_str);
        self.reason_locks.insert(pair.to_string(), (until_time, reason_str));
    }
    
    fn get_history(&self) -> &[ProtectionEvent] {
        &self.history
    }
    
    fn cleanup_expired(&mut self, current_time: u64) {
        self.reason_locks.retain(|_, &mut (until, _)| current_time < until);
    }
    
    fn get_config(&self) -> ProtectionConfig {
        ProtectionConfig {
            method: "AdvancedCooldown".to_string(),
            lookback_period: None,
            stop_duration: Some(self.stoploss_cooldown),
            extra: {
                let mut map = HashMap::new();
                map.insert("stoploss_cooldown".to_string(), serde_json::json!(self.stoploss_cooldown));
                map.insert("low_profit_cooldown".to_string(), serde_json::json!(self.low_profit_cooldown));
                map.insert("drawdown_cooldown".to_string(), serde_json::json!(self.drawdown_cooldown));
                map
            },
        }
    }
}
