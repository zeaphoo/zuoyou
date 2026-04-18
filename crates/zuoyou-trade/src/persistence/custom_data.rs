/// CustomData model for strategies to store arbitrary data
/// Similar to Freqtrade's CustomData feature
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Custom data container for trades
/// Allows strategies to store and retrieve custom data associated with trades
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CustomData {
    /// Internal storage
    data: HashMap<String, serde_json::Value>,
}

impl CustomData {
    /// Create new empty CustomData
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    /// Set a value
    pub fn set<T: Serialize>(&mut self, key: &str, value: T) -> Result<(), String> {
        let json_value = serde_json::to_value(value)
            .map_err(|e| format!("Failed to serialize value: {}", e))?;
        self.data.insert(key.to_string(), json_value);
        Ok(())
    }

    /// Get a value
    pub fn get(&self, key: &str) -> Option<&serde_json::Value> {
        self.data.get(key)
    }

    /// Get a value and deserialize it
    pub fn get_as<T: serde::de::DeserializeOwned>(&self, key: &str) -> Option<T> {
        let value = self.get(key)?;
        serde_json::from_value(value.clone()).ok()
    }

    /// Get a value as string
    pub fn get_string(&self, key: &str) -> Option<String> {
        self.get(key).and_then(|v| v.as_str()).map(|s| s.to_string())
    }

    /// Get a value as i64
    pub fn get_i64(&self, key: &str) -> Option<i64> {
        self.get(key).and_then(|v| v.as_i64())
    }

    /// Get a value as f64
    pub fn get_f64(&self, key: &str) -> Option<f64> {
        self.get(key).and_then(|v| v.as_f64())
    }

    /// Get a value as bool
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.get(key).and_then(|v| v.as_bool())
    }

    /// Check if key exists
    pub fn contains(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }

    /// Delete a key
    pub fn remove(&mut self, key: &str) -> Option<serde_json::Value> {
        self.data.remove(key)
    }

    /// Get number of entries
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Clear all data
    pub fn clear(&mut self) {
        self.data.clear();
    }

    /// Get all keys
    pub fn keys(&self) -> Vec<String> {
        self.data.keys().cloned().collect()
    }

    /// Get all data as HashMap
    pub fn to_hashmap(&self) -> &HashMap<String, serde_json::Value> {
        &self.data
    }

    /// Merge with another CustomData
    pub fn merge(&mut self, other: CustomData) {
        for (key, value) in other.data {
            self.data.insert(key, value);
        }
    }

    /// Convert to JSON string
    pub fn to_json_string(&self) -> Result<String, String> {
        serde_json::to_string_pretty(&self.data)
            .map_err(|e| format!("Failed to serialize: {}", e))
    }

    /// Load from JSON string
    pub fn from_json_string(json: &str) -> Result<Self, String> {
        let data: HashMap<String, serde_json::Value> = serde_json::from_str(json)
            .map_err(|e| format!("Failed to deserialize: {}", e))?;
        Ok(Self { data })
    }
}

/// Custom data manager for managing custom data across multiple trades
pub struct CustomDataManager {
    /// Per-trade custom data
    trade_data: HashMap<i64, CustomData>,
    /// Global custom data (not associated with specific trade)
    global_data: CustomData,
}

impl CustomDataManager {
    /// Create new CustomDataManager
    pub fn new() -> Self {
        Self {
            trade_data: HashMap::new(),
            global_data: CustomData::new(),
        }
    }

    /// Get mutable reference to trade custom data
    pub fn get_trade_data_mut(&mut self, trade_id: i64) -> &mut CustomData {
        self.trade_data.entry(trade_id).or_insert_with(CustomData::new)
    }

    /// Get immutable reference to trade custom data
    pub fn get_trade_data(&self, trade_id: i64) -> Option<&CustomData> {
        self.trade_data.get(&trade_id)
    }

    /// Set trade custom data
    pub fn set_trade_data<T: Serialize>(
        &mut self,
        trade_id: i64,
        key: &str,
        value: T,
    ) -> Result<(), String> {
        let trade_data = self.trade_data.entry(trade_id).or_insert_with(CustomData::new);
        trade_data.set(key, value)
    }

    /// Get trade custom data
    pub fn get_trade_data_value(&self, trade_id: i64, key: &str) -> Option<&serde_json::Value> {
        self.trade_data.get(&trade_id)?.get(key)
    }

    /// Get trade custom data as type
    pub fn get_trade_data_as<T: serde::de::DeserializeOwned>(
        &self,
        trade_id: i64,
        key: &str,
    ) -> Option<T> {
        self.trade_data.get(&trade_id)?.get_as(key)
    }

    /// Remove trade custom data
    pub fn remove_trade_data(&mut self, trade_id: i64, key: &str) -> Option<serde_json::Value> {
        self.trade_data.get_mut(&trade_id)?.remove(key)
    }

    /// Clear all data for a trade
    pub fn clear_trade_data(&mut self, trade_id: i64) {
        if let Some(trade_data) = self.trade_data.get_mut(&trade_id) {
            trade_data.clear();
        }
    }

    /// Remove all data for a trade
    pub fn remove_trade(&mut self, trade_id: i64) -> Option<CustomData> {
        self.trade_data.remove(&trade_id)
    }

    /// Get global custom data
    pub fn global_data(&self) -> &CustomData {
        &self.global_data
    }

    /// Get mutable reference to global custom data
    pub fn global_data_mut(&mut self) -> &mut CustomData {
        &mut self.global_data
    }

    /// Set global custom data
    pub fn set_global_data<T: Serialize>(&mut self, key: &str, value: T) -> Result<(), String> {
        self.global_data.set(key, value)
    }

    /// Get global custom data
    pub fn get_global_data(&self, key: &str) -> Option<&serde_json::Value> {
        self.global_data.get(key)
    }

    /// Get global custom data as type
    pub fn get_global_data_as<T: serde::de::DeserializeOwned>(&self, key: &str) -> Option<T> {
        self.global_data.get_as(key)
    }

    /// Get number of trades with custom data
    pub fn trade_count(&self) -> usize {
        self.trade_data.len()
    }

    /// Get all trade IDs
    pub fn trade_ids(&self) -> Vec<i64> {
        self.trade_data.keys().cloned().collect()
    }

    /// Clear all data
    pub fn clear_all(&mut self) {
        self.trade_data.clear();
        self.global_data.clear();
    }

    /// Get stats
    pub fn stats(&self) -> CustomDataStats {
        let total_trades = self.trade_data.len();
        let total_entries: usize = self.trade_data.values().map(|d| d.len()).sum();
        let global_entries = self.global_data.len();

        CustomDataStats {
            total_trades,
            total_entries,
            global_entries,
        }
    }
}

impl Default for CustomDataManager {
    fn default() -> Self {
        Self::new()
    }
}

/// CustomData statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomDataStats {
    pub total_trades: usize,
    pub total_entries: usize,
    pub global_entries: usize,
}

/// Helper trait for easy custom data access on Trade
pub trait HasCustomData {
    fn custom_data(&self) -> &CustomData;
    fn custom_data_mut(&mut self) -> &mut CustomData;
}

/// Example usage in strategy context
pub mod strategy_helpers {
    use super::*;

    /// Extension trait for strategies to easily work with custom data
    pub trait StrategyCustomDataExt {
        /// Get or create trade custom data
        fn get_or_create_trade_data(&mut self, trade_id: i64) -> &mut CustomData;
        
        /// Set trade entry reason
        fn set_entry_reason(&mut self, trade_id: i64, reason: &str) -> Result<(), String>;
        
        /// Get trade entry reason
        fn get_entry_reason(&self, trade_id: i64) -> Option<String>;
        
        /// Set trade exit reason
        fn set_exit_reason(&mut self, trade_id: i64, reason: &str) -> Result<(), String>;
        
        /// Get trade exit reason
        fn get_exit_reason(&self, trade_id: i64) -> Option<String>;
        
        /// Set custom indicator values
        fn set_indicators(&mut self, trade_id: i64, indicators: serde_json::Value) -> Result<(), String>;
        
        /// Get custom indicator values
        fn get_indicators(&self, trade_id: i64) -> Option<serde_json::Value>;
    }

    pub struct StrategyContext {
        pub custom_data_manager: CustomDataManager,
    }

    impl StrategyCustomDataExt for StrategyContext {
        fn get_or_create_trade_data(&mut self, trade_id: i64) -> &mut CustomData {
            self.custom_data_manager.get_trade_data_mut(trade_id)
        }

        fn set_entry_reason(&mut self, trade_id: i64, reason: &str) -> Result<(), String> {
            self.custom_data_manager.set_trade_data(trade_id, "entry_reason", reason)
        }

        fn get_entry_reason(&self, trade_id: i64) -> Option<String> {
            self.custom_data_manager.get_trade_data_value(trade_id, "entry_reason")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        }

        fn set_exit_reason(&mut self, trade_id: i64, reason: &str) -> Result<(), String> {
            self.custom_data_manager.set_trade_data(trade_id, "exit_reason", reason)
        }

        fn get_exit_reason(&self, trade_id: i64) -> Option<String> {
            self.custom_data_manager.get_trade_data_value(trade_id, "exit_reason")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        }

        fn set_indicators(&mut self, trade_id: i64, indicators: serde_json::Value) -> Result<(), String> {
            self.custom_data_manager.set_trade_data(trade_id, "indicators", indicators)
        }

        fn get_indicators(&self, trade_id: i64) -> Option<serde_json::Value> {
            self.custom_data_manager.get_trade_data_value(trade_id, "indicators").cloned()
        }
    }
}
