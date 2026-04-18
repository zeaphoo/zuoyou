/// ProtectionManager - manages all protection plugins
/// Mirrors freqtrade's ProtectionManager exactly
use super::interface::{IProtection, ProtectionReturn};
use crate::errors::Result;
use crate::persistence::models::{PairLock, Trade};
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use tracing::{debug, info};

pub struct ProtectionManager {
    protections: Vec<Box<dyn IProtection>>,
    /// Active pair locks: pair -> PairLock
    pair_locks: HashMap<String, PairLock>,
    /// Global lock
    global_lock: Option<PairLock>,
    /// Protection statistics
    stats: ProtectionStats,
    /// Protection history (audit log)
    history: Vec<ProtectionHistoryEntry>,
    next_id: i64,
}

/// Protection statistics
#[derive(Debug, Clone, Default)]
pub struct ProtectionStats {
    /// Total number of locks triggered
    pub total_locks: u64,
    /// Total number of global stops
    pub total_global_stops: u64,
    /// Locks per pair
    pub locks_per_pair: HashMap<String, u64>,
    /// Locks per protection type
    pub locks_per_protection: HashMap<String, u64>,
    /// Last protection run time
    pub last_protection_run: Option<DateTime<Utc>>,
}

/// Protection history entry
#[derive(Debug, Clone)]
pub struct ProtectionHistoryEntry {
    pub timestamp: DateTime<Utc>,
    pub protection_name: String,
    pub event_type: String,  // "global_stop", "pair_lock", "unlock"
    pub pair: String,
    pub reason: String,
    pub until: Option<DateTime<Utc>>,
}

impl ProtectionManager {
    pub fn new(protections: Vec<Box<dyn IProtection>>) -> Self {
        Self {
            protections,
            pair_locks: HashMap::new(),
            global_lock: None,
            stats: ProtectionStats::default(),
            history: Vec::new(),
            next_id: 1,
        }
    }

    /// Run all protections and update locks
    /// Mirrors freqtrade's ProtectionManager.run_global_stop() + stop_per_pair()
    pub fn run_all_protections(
        &mut self,
        current_time: DateTime<Utc>,
        trades: &[Trade],
    ) -> Result<()> {
        // Update last run time
        self.stats.last_protection_run = Some(current_time);
        
        // Check global stops - collect results first to avoid borrow conflicts
        let global_locks: Vec<ProtectionReturn> = {
            let mut results = Vec::new();
            for protection in &self.protections {
                if let Some(ret) = protection.global_stop(current_time, trades)?
                    && ret.lock {
                        results.push(ret);
                    }
            }
            results
        };
        
        // Apply global locks
        for ret in global_locks {
            self.set_global_lock(ret, current_time);
        }

        // Check per-pair stops for all pairs that have trades
        let pairs: Vec<String> = trades.iter()
            .map(|t| t.pair.clone())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();

        for pair in &pairs {
            // Collect lock results first
            let pair_locks: Vec<ProtectionReturn> = {
                let mut results = Vec::new();
                for protection in &self.protections {
                    if let Some(ret) = protection.stop_per_pair(pair, current_time, trades)?
                        && ret.lock {
                            results.push(ret);
                        }
                }
                results
            };
            
            // Apply pair locks
            for ret in pair_locks {
                self.lock_pair(pair, ret, current_time, "*");
            }
        }

        // Clean up expired locks
        self.cleanup_expired(current_time);
        Ok(())
    }

    fn set_global_lock(&mut self, ret: ProtectionReturn, current_time: DateTime<Utc>) {
        info!("Global lock set until {}: {}", ret.until, ret.reason);
        self.global_lock = Some(PairLock {
            id: self.next_id(),
            pair: "*".to_string(),
            lock_time: current_time,
            lock_end_time: ret.until,
            reason: Some(ret.reason.clone()),
            active: true,
            side: "*".to_string(),
            created_at: current_time,
        });
        
        // Update statistics
        self.stats.total_global_stops += 1;
        self.stats.total_locks += 1;
        
        // Add to history
        self.history.push(ProtectionHistoryEntry {
            timestamp: current_time,
            protection_name: ret.reason.split(':').next().unwrap_or("unknown").to_string(),
            event_type: "global_stop".to_string(),
            pair: "*".to_string(),
            reason: ret.reason,
            until: Some(ret.until),
        });
    }

    fn lock_pair(&mut self, pair: &str, ret: ProtectionReturn, current_time: DateTime<Utc>, side: &str) {
        info!("Pair {} locked until {}: {}", pair, ret.until, ret.reason);
        let id = self.next_id();
        self.pair_locks.insert(pair.to_string(), PairLock {
            id,
            pair: pair.to_string(),
            lock_time: current_time,
            lock_end_time: ret.until,
            reason: Some(ret.reason.clone()),
            active: true,
            side: side.to_string(),
            created_at: current_time,
        });
        
        // Update statistics
        self.stats.total_locks += 1;
        *self.stats.locks_per_pair.entry(pair.to_string()).or_insert(0) += 1;
        
        // Add to history
        self.history.push(ProtectionHistoryEntry {
            timestamp: current_time,
            protection_name: ret.reason.split(':').next().unwrap_or("unknown").to_string(),
            event_type: "pair_lock".to_string(),
            pair: pair.to_string(),
            reason: ret.reason,
            until: Some(ret.until),
        });
    }

    /// Check if a pair is locked (global or per-pair)
    /// Mirrors freqtrade's PairLocks.is_pair_locked()
    pub fn is_pair_locked(&self, pair: &str, current_time: DateTime<Utc>, side: &str) -> bool {
        // Check global lock
        if let Some(ref lock) = self.global_lock
            && lock.is_active(current_time) && lock.applies_to_side(side) {
                debug!("Global lock active for {}", pair);
                return true;
            }
        // Check pair lock
        if let Some(lock) = self.pair_locks.get(pair)
            && lock.is_active(current_time) && lock.applies_to_side(side) {
                debug!("Pair {} is locked", pair);
                return true;
            }
        false
    }

    /// Manually lock a pair (e.g. from strategy)
    pub fn lock_pair_manual(
        &mut self,
        pair: &str,
        until: DateTime<Utc>,
        reason: &str,
        current_time: DateTime<Utc>,
        side: &str,
    ) {
        self.lock_pair(pair, ProtectionReturn::new(true, until, reason), current_time, side);
    }

    /// Unlock a pair manually
    pub fn unlock_pair(&mut self, pair: &str) {
        info!("Unlocking pair {}", pair);
        
        // Add to history
        self.history.push(ProtectionHistoryEntry {
            timestamp: Utc::now(),
            protection_name: "manual".to_string(),
            event_type: "unlock".to_string(),
            pair: pair.to_string(),
            reason: "Manual unlock".to_string(),
            until: None,
        });
        
        self.pair_locks.remove(pair);
    }

    /// Unlock all pairs
    pub fn unlock_all(&mut self) {
        info!("Unlocking all pairs");
        
        // Add to history
        self.history.push(ProtectionHistoryEntry {
            timestamp: Utc::now(),
            protection_name: "manual".to_string(),
            event_type: "unlock".to_string(),
            pair: "*".to_string(),
            reason: "Manual unlock all".to_string(),
            until: None,
        });
        
        self.pair_locks.clear();
        self.global_lock = None;
    }

    /// Get all active locks
    pub fn get_all_locks(&self, current_time: DateTime<Utc>) -> Vec<&PairLock> {
        let mut locks: Vec<&PairLock> = self.pair_locks.values()
            .filter(|l| l.is_active(current_time))
            .collect();
        if let Some(ref gl) = self.global_lock
            && gl.is_active(current_time) {
                locks.push(gl);
            }
        locks
    }

    fn cleanup_expired(&mut self, current_time: DateTime<Utc>) {
        let expired_count = self.pair_locks.len();
        self.pair_locks.retain(|_, lock| lock.is_active(current_time));
        let removed = expired_count - self.pair_locks.len();
        
        if let Some(ref gl) = self.global_lock
            && !gl.is_active(current_time) {
                self.global_lock = None;
            }
        
        if removed > 0 {
            debug!("Cleaned up {} expired locks", removed);
        }
    }

    fn next_id(&mut self) -> i64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    
    // ==================== Statistics and History Methods ====================
    
    /// Get protection statistics
    pub fn get_stats(&self) -> &ProtectionStats {
        &self.stats
    }
    
    /// Get protection history
    pub fn get_history(&self) -> &[ProtectionHistoryEntry] {
        &self.history
    }
    
    /// Get filtered protection history
    pub fn get_history_filtered(
        &self,
        pair: Option<&str>,
        event_type: Option<&str>,
        since: Option<DateTime<Utc>>,
    ) -> Vec<&ProtectionHistoryEntry> {
        self.history.iter()
            .filter(|entry| {
                if let Some(p) = pair {
                    if entry.pair != p && entry.pair != "*" {
                        return false;
                    }
                }
                if let Some(et) = event_type {
                    if entry.event_type != et {
                        return false;
                    }
                }
                if let Some(s) = since {
                    if entry.timestamp < s {
                        return false;
                    }
                }
                true
            })
            .collect()
    }
    
    /// Get lock statistics for a specific pair
    pub fn get_pair_lock_stats(&self, pair: &str) -> PairLockStats {
        let total_locks = self.stats.locks_per_pair.get(pair).copied().unwrap_or(0);
        let is_currently_locked = self.pair_locks.contains_key(pair);
        
        let last_lock = self.history.iter()
            .filter(|e| e.pair == pair && e.event_type == "pair_lock")
            .last()
            .cloned();
        
        PairLockStats {
            pair: pair.to_string(),
            total_locks,
            is_currently_locked,
            last_lock,
        }
    }
    
    /// Get summary report of all protections
    pub fn get_summary_report(&self, current_time: DateTime<Utc>) -> ProtectionSummaryReport {
        let active_locks = self.get_all_locks(current_time);
        let locked_pairs_count = active_locks.iter()
            .filter(|l| l.pair != "*")
            .count();
        
        ProtectionSummaryReport {
            total_protections: self.protections.len() as u64,
            active_locks: active_locks.len() as u64,
            locked_pairs_count: locked_pairs_count as u64,
            global_lock_active: self.global_lock.is_some(),
            total_locks_triggered: self.stats.total_locks,
            total_global_stops: self.stats.total_global_stops,
            last_protection_run: self.stats.last_protection_run,
        }
    }
    
    /// Update last protection run time
    pub fn update_last_run_time(&mut self, current_time: DateTime<Utc>) {
        self.stats.last_protection_run = Some(current_time);
    }
}

/// Pair lock statistics
#[derive(Debug, Clone)]
pub struct PairLockStats {
    pub pair: String,
    pub total_locks: u64,
    pub is_currently_locked: bool,
    pub last_lock: Option<ProtectionHistoryEntry>,
}

/// Protection summary report
#[derive(Debug, Clone)]
pub struct ProtectionSummaryReport {
    pub total_protections: u64,
    pub active_locks: u64,
    pub locked_pairs_count: u64,
    pub global_lock_active: bool,
    pub total_locks_triggered: u64,
    pub total_global_stops: u64,
    pub last_protection_run: Option<DateTime<Utc>>,
}
