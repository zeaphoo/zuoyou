/// Pairlock middleware - mirrors Freqtrade's pairlock_middleware
use crate::errors::Result;
use crate::persistence::pairlock::{PairLock, PairLockManager};
use chrono::{DateTime, Utc};
use tracing::debug;

/// Middleware for pair lock operations
pub struct PairLockMiddleware {
    repo: PairLockRepository,
}

impl PairLockMiddleware {
    pub fn new(repo: PairLockRepository) -> Self {
        Self { repo }
    }

    /// Lock a pair for trading
    pub async fn lock_pair(&self, pair: &str, until: DateTime<Utc>, reason: &str, side: &str) -> Result<i64> {
        debug!("Locking pair {} until {} (reason: {}, side: {})", pair, until, reason, side);
        self.repo.create(pair, until, reason, side).await
    }

    /// Check if a pair is locked
    pub async fn is_pair_locked(&self, pair: &str, now: DateTime<Utc>, side: &str) -> bool {
        self.repo.is_locked(pair, now, side).await
    }

    /// Get active locks for a pair
    pub async fn get_pair_locks(&self, pair: &str) -> Result<Vec<crate::persistence::pairlock::PairLock>> {
        self.repo.get_active_locks(pair).await
    }

    /// Delete a lock
    pub async fn delete_lock(&self, lock_id: i64) -> Result<()> {
        self.repo.delete(lock_id).await
    }

    /// Delete all locks for a pair
    pub async fn delete_pair_locks(&self, pair: &str) -> Result<usize> {
        self.repo.delete_by_pair(pair).await
    }

    /// Clean expired locks
    pub async fn clean_expired_locks(&self, now: DateTime<Utc>) -> Result<usize> {
        self.repo.clean_expired(now).await
    }
}
