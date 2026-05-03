use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::debug;

/// IProtection interface - complete protection interface definition
#[async_trait::async_trait]
pub trait IProtection: Send + Sync {
    /// Get the name of this protection
    fn name(&self) -> &str;
    
    /// Check if pair is protected
    fn is_pair_protected(&self, pair: &str, current_time: u64) -> bool;
    
    /// Lock a pair
    fn lock_pair(&mut self, pair: &str, until_time: u64, reason: Option<&str>);
    
    /// Get protection history
    fn get_history(&self) -> &[ProtectionEvent];
    
    /// Clean up expired locks
    fn cleanup_expired(&mut self, current_time: u64);
    
    /// Get configuration
    fn get_config(&self) -> ProtectionConfig;

    /// Check if this protection has a per-pair stop
    fn has_local_stop(&self) -> bool {
        false
    }

    /// Check if this protection has a global stop
    fn has_global_stop(&self) -> bool {
        false
    }

    /// Stop per pair - returns lock info if triggered
    fn stop_per_pair(
        &self,
        _pair: &str,
        _current_time: u64,
        _side: &str,
        _starting_balance: f64,
    ) -> Option<ProtectionLockInfo> {
        None
    }

    /// Global stop - returns lock info if triggered
    fn global_stop(
        &self,
        _current_time: u64,
        _side: &str,
        _starting_balance: f64,
    ) -> Option<ProtectionLockInfo> {
        None
    }
}

/// Protection lock info returned by stop_per_pair and global_stop
#[derive(Debug, Clone)]
pub struct ProtectionLockInfo {
    pub until: u64,
    pub reason: String,
    pub lock_side: String,
}

/// Protection configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtectionConfig {
    pub method: String,
    pub lookback_period: Option<u64>,
    pub stop_duration: Option<u64>,
    #[serde(flatten)]
    pub extra: std::collections::HashMap<String, serde_json::Value>,
}

/// Protection event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtectionEvent {
    pub pair: String,
    pub lock_time: u64,
    pub unlock_time: u64,
    pub reason: String,
    pub protection_type: String,
}

/// Pair lock information
#[derive(Debug, Clone)]
pub struct PairLock {
    pub pair: String,
    pub lock_time: u64,
    pub unlock_time: u64,
    pub reason: String,
    pub active: bool,
}

impl PairLock {
    pub fn is_expired(&self, current_time: u64) -> bool {
        current_time >= self.unlock_time
    }
}

/// Protection manager - manages all protections
pub struct ProtectionManager {
    protections: Vec<Box<dyn IProtection>>,
    locked_pairs: std::collections::HashMap<String, PairLock>,
    history: Vec<ProtectionEvent>,
    global_stop: bool,
    global_stop_until: Option<u64>,
}

impl ProtectionManager {
    pub fn new() -> Self {
        Self {
            protections: Vec::new(),
            locked_pairs: std::collections::HashMap::new(),
            history: Vec::new(),
            global_stop: false,
            global_stop_until: None,
        }
    }
    
    /// Add a protection
    pub fn add_protection(&mut self, protection: Box<dyn IProtection>) {
        debug!("Adding protection: {}", protection.name());
        self.protections.push(protection);
    }
    
    /// Check if pair can be traded
    pub fn can_trade(&self, pair: &str) -> bool {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        
        // Check global stop
        if self.global_stop {
            if let Some(until) = self.global_stop_until {
                if current_time < until {
                    return false;
                }
            }
        }
        
        // Check if pair is locked
        if let Some(lock) = self.locked_pairs.get(pair) {
            if !lock.is_expired(current_time) {
                return false;
            }
        }

        // Check global pair lock (pair="*" or pair="")
        if self.is_global_locked(current_time) {
            return false;
        }
        
        // Check all protections
        for protection in &self.protections {
            if protection.is_pair_protected(pair, current_time) {
                return false;
            }
        }
        
        true
    }

    /// Check if global pair lock is active - mirrors Freqtrade PairLocks.is_global_lock(side="*")
    pub fn can_trade_global(&self) -> bool {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        
        if self.global_stop {
            if let Some(until) = self.global_stop_until {
                if current_time < until {
                    return false;
                }
            }
        }

        !self.is_global_locked(current_time)
    }

    /// Check if any global lock (pair="*") is active
    fn is_global_locked(&self, current_time: u64) -> bool {
        self.locked_pairs.iter().any(|(pair, lock)| {
            (pair.as_str() == "*" || pair.is_empty()) && !lock.is_expired(current_time)
        })
    }

    /// Get the longest global lock - mirrors Freqtrade PairLocks.get_pair_longest_lock("*")
    pub fn get_global_longest_lock(&self) -> Option<PairLock> {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        
        self.locked_pairs.iter()
            .filter(|(pair, lock)| (pair.as_str() == "*" || pair.is_empty()) && !lock.is_expired(current_time))
            .max_by_key(|(_, lock)| lock.unlock_time)
            .map(|(_, lock)| lock.clone())
    }
    
    /// Lock a pair
    pub fn lock_pair(&mut self, pair: &str, duration: u64, reason: &str) {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        
        let unlock_time = current_time + duration;
        
        let lock = PairLock {
            pair: pair.to_string(),
            lock_time: current_time,
            unlock_time,
            reason: reason.to_string(),
            active: true,
        };
        
        debug!("Locking pair {} for {} seconds: {}", pair, duration, reason);
        self.locked_pairs.insert(pair.to_string(), lock);
        
        // Add to history
        self.history.push(ProtectionEvent {
            pair: pair.to_string(),
            lock_time: current_time,
            unlock_time,
            reason: reason.to_string(),
            protection_type: "manual".to_string(),
        });
    }
    
    /// Unlock a pair
    pub fn unlock_pair(&mut self, pair: &str) {
        if let Some(lock) = self.locked_pairs.get_mut(pair) {
            lock.active = false;
            debug!("Unlocking pair {}", pair);
        }
    }
    
    /// Unlock all pairs
    pub fn unlock_all(&mut self) {
        for (_, lock) in self.locked_pairs.iter_mut() {
            lock.active = false;
        }
        debug!("All pairs unlocked");
    }
    
    /// Trigger global stop
    pub fn trigger_global_stop(&mut self, duration: u64, reason: &str) {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        
        self.global_stop = true;
        self.global_stop_until = Some(current_time + duration);
        
        debug!("Global stop triggered for {} seconds: {}", duration, reason);
    }
    
    /// Clear global stop
    pub fn clear_global_stop(&mut self) {
        self.global_stop = false;
        self.global_stop_until = None;
        debug!("Global stop cleared");
    }
    
    /// Check if global stop is active
    pub fn is_global_stopped(&self) -> bool {
        if !self.global_stop {
            return false;
        }
        
        if let Some(until) = self.global_stop_until {
            let current_time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            current_time < until
        } else {
            false
        }
    }
    
    /// Clean up expired locks
    pub fn cleanup_expired(&mut self) {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        
        self.locked_pairs.retain(|_, lock| !lock.is_expired(current_time));
        
        // Also cleanup protections
        for protection in &mut self.protections {
            protection.cleanup_expired(current_time);
        }
    }
    
    /// Get locked pairs
    pub fn get_locked_pairs(&self) -> Vec<&PairLock> {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        
        self.locked_pairs.values()
            .filter(|lock| !lock.is_expired(current_time))
            .collect()
    }
    
    /// Get protection history
    pub fn get_history(&self) -> &[ProtectionEvent] {
        &self.history
    }
    
    /// Get number of protections
    pub fn protection_count(&self) -> usize {
        self.protections.len()
    }

    /// Check protections per pair - mirrors Freqtrade ProtectionManager.stop_per_pair()
    /// Iterates through all protection handlers and checks if any triggers a lock
    pub fn check_protections(&mut self, pair: &str, side: &str, starting_balance: f64) -> Option<PairLock> {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        for protection in &self.protections {
            if protection.has_local_stop() {
                if let Some(lock_info) = protection.stop_per_pair(pair, current_time, side, starting_balance) {
                    // Check if pair is already locked
                    if !self.is_pair_locked(pair, lock_info.until, side) {
                        let reason = lock_info.reason.clone();
                        let lock = PairLock {
                            pair: pair.to_string(),
                            lock_time: current_time,
                            unlock_time: lock_info.until,
                            reason: reason.clone(),
                            active: true,
                        };
                        debug!("Protection triggered for pair {}: {} until {}", pair, reason, lock_info.until);
                        self.locked_pairs.insert(pair.to_string(), lock.clone());
                        self.history.push(ProtectionEvent {
                            pair: pair.to_string(),
                            lock_time: current_time,
                            unlock_time: lock_info.until,
                            reason,
                            protection_type: "local_stop".to_string(),
                        });
                        return Some(lock);
                    }
                }
            }
        }
        None
    }

    /// Check global protections - mirrors Freqtrade ProtectionManager.global_stop()
    /// Iterates through all protection handlers and checks if any triggers a global lock
    pub fn check_global_protections(&mut self, side: &str, starting_balance: f64) -> Option<PairLock> {
        let current_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        for protection in &self.protections {
            if protection.has_global_stop() {
                if let Some(lock_info) = protection.global_stop(current_time, side, starting_balance) {
                    // Check if global lock is already active
                    if !self.is_global_locked(current_time) {
                        let reason = lock_info.reason.clone();
                        let lock = PairLock {
                            pair: "*".to_string(),
                            lock_time: current_time,
                            unlock_time: lock_info.until,
                            reason: reason.clone(),
                            active: true,
                        };
                        debug!("Global protection triggered: {} until {}", reason, lock_info.until);
                        self.locked_pairs.insert("*".to_string(), lock.clone());
                        self.history.push(ProtectionEvent {
                            pair: "*".to_string(),
                            lock_time: current_time,
                            unlock_time: lock_info.until,
                            reason,
                            protection_type: "global_stop".to_string(),
                        });
                        return Some(lock);
                    }
                }
            }
        }
        None
    }

    /// Check if a pair is locked until a specific time
    fn is_pair_locked(&self, pair: &str, until_time: u64, side: &str) -> bool {
        if let Some(lock) = self.locked_pairs.get(pair) {
            lock.unlock_time > until_time && lock.active
        } else {
            false
        }
    }
}

/// Cooldown period protection
pub struct CooldownPeriod {
    cooldown_duration: u64,
    lookback_period: u64,
    locked_pairs: std::collections::HashMap<String, u64>,
}

impl CooldownPeriod {
    pub fn new(cooldown_duration: u64, lookback_period: u64) -> Self {
        Self {
            cooldown_duration,
            lookback_period,
            locked_pairs: std::collections::HashMap::new(),
        }
    }
}

#[async_trait::async_trait]
impl IProtection for CooldownPeriod {
    fn name(&self) -> &str {
        "CooldownPeriod"
    }
    
    fn is_pair_protected(&self, pair: &str, current_time: u64) -> bool {
        if let Some(&lock_time) = self.locked_pairs.get(pair) {
            current_time < lock_time + self.cooldown_duration
        } else {
            false
        }
    }
    
    fn lock_pair(&mut self, pair: &str, until_time: u64, _reason: Option<&str>) {
        debug!("CooldownPeriod: Locking pair {} until {}", pair, until_time);
        self.locked_pairs.insert(pair.to_string(), until_time);
    }
    
    fn get_history(&self) -> &[ProtectionEvent] {
        // CooldownPeriod doesn't maintain history
        &[]
    }
    
    fn cleanup_expired(&mut self, current_time: u64) {
        self.locked_pairs.retain(|_, &mut time| {
            current_time < time + self.cooldown_duration
        });
    }
    
    fn get_config(&self) -> ProtectionConfig {
        ProtectionConfig {
            method: "CooldownPeriod".to_string(),
            lookback_period: Some(self.lookback_period),
            stop_duration: Some(self.cooldown_duration),
            extra: std::collections::HashMap::new(),
        }
    }
}
