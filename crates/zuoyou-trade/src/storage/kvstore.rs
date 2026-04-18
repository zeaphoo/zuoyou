/// Key-Value Store for strategies to persist custom data
/// Provides a simple interface for storing and retrieving arbitrary data
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, warn};

/// Key-Value store entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KVEntry {
    /// Key
    pub key: String,
    /// Value (stored as JSON)
    pub value: serde_json::Value,
    /// Created timestamp
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// Last updated timestamp
    pub updated_at: chrono::DateTime<chrono::Utc>,
    /// Optional expiry timestamp
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl KVEntry {
    /// Create a new entry
    pub fn new(key: String, value: serde_json::Value) -> Self {
        let now = chrono::Utc::now();
        Self {
            key,
            value,
            created_at: now,
            updated_at: now,
            expires_at: None,
        }
    }

    /// Set expiry time
    pub fn with_expiry(mut self, expires_at: chrono::DateTime<chrono::Utc>) -> Self {
        self.expires_at = Some(expires_at);
        self
    }

    /// Check if entry is expired
    pub fn is_expired(&self) -> bool {
        if let Some(expires_at) = self.expires_at {
            chrono::Utc::now() > expires_at
        } else {
            false
        }
    }

    /// Update value
    pub fn update(&mut self, value: serde_json::Value) {
        self.value = value;
        self.updated_at = chrono::Utc::now();
    }
}

/// Key-Value Store
/// Thread-safe storage for strategy custom data
pub struct KeyValueStore {
    /// In-memory storage
    store: Arc<RwLock<HashMap<String, KVEntry>>>,
    /// Maximum number of entries (0 = unlimited)
    max_entries: usize,
}

impl KeyValueStore {
    /// Create a new KeyValueStore
    pub fn new(max_entries: usize) -> Self {
        Self {
            store: Arc::new(RwLock::new(HashMap::new())),
            max_entries,
        }
    }

    /// Create with unlimited entries
    pub fn unlimited() -> Self {
        Self::new(0)
    }

    /// Set a value
    pub async fn set(&self, key: &str, value: serde_json::Value) -> Result<(), String> {
        let mut store = self.store.write().await;

        // Check max entries
        if self.max_entries > 0 && !store.contains_key(key) && store.len() >= self.max_entries {
            return Err(format!("KeyValueStore is full (max {} entries)", self.max_entries));
        }

        if let Some(entry) = store.get_mut(key) {
            // Update existing
            entry.update(value);
            debug!("Updated key: {}", key);
        } else {
            // Insert new
            let entry = KVEntry::new(key.to_string(), value);
            store.insert(key.to_string(), entry);
            debug!("Set key: {}", key);
        }

        Ok(())
    }

    /// Set a value with expiry
    pub async fn set_with_expiry(
        &self,
        key: &str,
        value: serde_json::Value,
        ttl_seconds: i64,
    ) -> Result<(), String> {
        let expires_at = chrono::Utc::now() + chrono::Duration::seconds(ttl_seconds);
        let entry = KVEntry::new(key.to_string(), value).with_expiry(expires_at);

        let mut store = self.store.write().await;
        if self.max_entries > 0 && !store.contains_key(key) && store.len() >= self.max_entries {
            return Err(format!("KeyValueStore is full (max {} entries)", self.max_entries));
        }

        store.insert(key.to_string(), entry);
        debug!("Set key with TTL: {} ({}s)", key, ttl_seconds);
        Ok(())
    }

    /// Get a value
    pub async fn get(&self, key: &str) -> Option<serde_json::Value> {
        let store = self.store.read().await;
        
        if let Some(entry) = store.get(key) {
            if entry.is_expired() {
                warn!("Key expired: {}", key);
                return None;
            }
            Some(entry.value.clone())
        } else {
            None
        }
    }

    /// Get a value as a specific type
    pub async fn get_as<T: serde::de::DeserializeOwned>(&self, key: &str) -> Option<T> {
        let value = self.get(key).await?;
        serde_json::from_value(value).ok()
    }

    /// Get a value as string
    pub async fn get_string(&self, key: &str) -> Option<String> {
        let value = self.get(key).await?;
        value.as_str().map(|s| s.to_string())
    }

    /// Get a value as i64
    pub async fn get_i64(&self, key: &str) -> Option<i64> {
        let value = self.get(key).await?;
        value.as_i64()
    }

    /// Get a value as f64
    pub async fn get_f64(&self, key: &str) -> Option<f64> {
        let value = self.get(key).await?;
        value.as_f64()
    }

    /// Get a value as bool
    pub async fn get_bool(&self, key: &str) -> Option<bool> {
        let value = self.get(key).await?;
        value.as_bool()
    }

    /// Check if key exists
    pub async fn contains(&self, key: &str) -> bool {
        let store = self.store.read().await;
        if let Some(entry) = store.get(key) {
            !entry.is_expired()
        } else {
            false
        }
    }

    /// Delete a key
    pub async fn delete(&self, key: &str) -> bool {
        let mut store = self.store.write().await;
        if store.remove(key).is_some() {
            debug!("Deleted key: {}", key);
            true
        } else {
            false
        }
    }

    /// Get all keys
    pub async fn keys(&self) -> Vec<String> {
        let store = self.store.read().await;
        store.iter()
            .filter(|(_, entry)| !entry.is_expired())
            .map(|(key, _)| key.clone())
            .collect()
    }

    /// Get entry count (excluding expired)
    pub async fn len(&self) -> usize {
        let store = self.store.read().await;
        store.values()
            .filter(|entry| !entry.is_expired())
            .count()
    }

    /// Check if store is empty
    pub async fn is_empty(&self) -> bool {
        self.len().await == 0
    }

    /// Clear all entries
    pub async fn clear(&self) {
        let mut store = self.store.write().await;
        store.clear();
        debug!("Cleared all entries from KeyValueStore");
    }

    /// Remove expired entries
    pub async fn cleanup_expired(&self) -> usize {
        let mut store = self.store.write().await;
        let before = store.len();
        store.retain(|_, entry| !entry.is_expired());
        let removed = before - store.len();
        
        if removed > 0 {
            debug!("Cleaned up {} expired entries", removed);
        }
        
        removed
    }

    /// Get all entries (for debugging/inspection)
    pub async fn get_all(&self) -> HashMap<String, KVEntry> {
        let store = self.store.read().await;
        store.clone()
    }

    /// Get stats
    pub async fn stats(&self) -> KVStoreStats {
        let store = self.store.read().await;
        let total = store.len();
        let expired = store.values().filter(|e| e.is_expired()).count();
        let active = total - expired;

        KVStoreStats {
            total,
            active,
            expired,
            max_entries: self.max_entries,
        }
    }
}

/// KeyValueStore statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KVStoreStats {
    pub total: usize,
    pub active: usize,
    pub expired: usize,
    pub max_entries: usize,
}

/// Per-trade custom data store
/// Associates data with specific trade IDs
pub struct TradeDataStore {
    kv_store: KeyValueStore,
}

impl TradeDataStore {
    /// Create a new TradeDataStore
    pub fn new() -> Self {
        Self {
            kv_store: KeyValueStore::unlimited(),
        }
    }

    /// Generate key for trade data
    fn trade_key(trade_id: i64, data_key: &str) -> String {
        format!("trade:{}:{}", trade_id, data_key)
    }

    /// Set trade data
    pub async fn set(&self, trade_id: i64, key: &str, value: serde_json::Value) -> Result<(), String> {
        let full_key = Self::trade_key(trade_id, key);
        self.kv_store.set(&full_key, value).await
    }

    /// Get trade data
    pub async fn get(&self, trade_id: i64, key: &str) -> Option<serde_json::Value> {
        let full_key = Self::trade_key(trade_id, key);
        self.kv_store.get(&full_key).await
    }

    /// Delete trade data
    pub async fn delete(&self, trade_id: i64, key: &str) -> bool {
        let full_key = Self::trade_key(trade_id, key);
        self.kv_store.delete(&full_key).await
    }

    /// Get all keys for a trade
    pub async fn trade_keys(&self, trade_id: i64) -> Vec<String> {
        let prefix = format!("trade:{}:", trade_id);
        let all_keys = self.kv_store.keys().await;
        all_keys.into_iter()
            .filter(|k| k.starts_with(&prefix))
            .map(|k| k[prefix.len()..].to_string())
            .collect()
    }

    /// Delete all data for a trade
    pub async fn delete_trade_data(&self, trade_id: i64) {
        let keys = self.trade_keys(trade_id).await;
        for key in keys {
            self.delete(trade_id, &key).await;
        }
    }
}

impl Default for TradeDataStore {
    fn default() -> Self {
        Self::new()
    }
}
