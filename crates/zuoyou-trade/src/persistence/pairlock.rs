/// PairLock model
/// 
/// Represents a pair lock in the database

use sqlx::FromRow;
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};

/// PairLock model
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct PairLock {
    pub id: i64,
    pub pair: String,
    pub side: Option<String>, // "long", "short", or None for both
    pub reason: String,
    pub until: DateTime<Utc>,
    pub active: bool,
    pub created_at: DateTime<Utc>,
}

impl PairLock {
    /// Check if lock is currently active
    pub fn is_active(&self, now: DateTime<Utc>) -> bool {
        self.active && self.until > now
    }
    
    /// Get remaining lock duration in seconds
    pub fn remaining_seconds(&self, now: DateTime<Utc>) -> i64 {
        if self.until > now {
            (self.until - now).num_seconds()
        } else {
            0
        }
    }
}

/// PairLock filter for querying locks
#[derive(Debug, Clone, Default)]
pub struct PairLockFilter {
    pub pair: Option<String>,
    pub side: Option<String>,
    pub active_only: bool,
}

/// PairLock manager
pub struct PairLockManager;

impl PairLockManager {
    /// Check if a pair is locked
    pub fn is_locked(pair: &str, side: Option<&str>, locks: &[PairLock], now: DateTime<Utc>) -> bool {
        locks.iter().any(|lock| {
            lock.pair == pair 
                && lock.is_active(now)
                && (lock.side.is_none() || lock.side.as_deref() == side)
        })
    }
    
    /// Get active locks for a pair
    pub fn get_active_locks<'a>(pair: &str, locks: &'a [PairLock], now: DateTime<Utc>) -> Vec<&'a PairLock> {
        locks.iter()
            .filter(|lock| lock.pair == pair && lock.is_active(now))
            .collect()
    }

    /// Check if global lock is active (pair="*" or pair="") - mirrors Freqtrade PairLocks.is_global_lock()
    pub fn is_global_lock(locks: &[PairLock], now: DateTime<Utc>) -> bool {
        locks.iter().any(|lock| {
            (lock.pair == "*" || lock.pair.is_empty()) && lock.is_active(now)
        })
    }

    /// Get the longest global lock - mirrors Freqtrade PairLocks.get_pair_longest_lock("*")
    pub fn get_global_longest_lock(locks: &[PairLock], now: DateTime<Utc>) -> Option<&PairLock> {
        locks.iter()
            .filter(|lock| (lock.pair == "*" || lock.pair.is_empty()) && lock.is_active(now))
            .max_by_key(|lock| lock.until)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pair_lock_is_active() {
        let lock = PairLock {
            id: 1,
            pair: "BTC/USDT".to_string(),
            side: None,
            reason: "Test".to_string(),
            until: Utc::now() + chrono::Duration::hours(1),
            active: true,
            created_at: Utc::now(),
        };
        
        assert!(lock.is_active(Utc::now()));
        assert!(!lock.is_active(Utc::now() + chrono::Duration::hours(2)));
    }
}
