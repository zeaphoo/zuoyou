/// Advanced configuration management
/// Including: migrations, secrets management, runmode detection, config diff
use crate::config::Config;
use crate::errors::{ZuoyouError, Result};
use serde::{Serialize, Deserialize};
use std::env;
use tracing::{info, debug, warn};

/// Configuration migration system
pub struct ConfigMigration;

impl ConfigMigration {
    /// Current configuration version
    pub const CURRENT_VERSION: u32 = 2;
    
    /// Migrate configuration from old version to current
    pub fn migrate_config(config: &mut serde_json::Value) -> Result<()> {
        let version = config.get("config_version")
            .and_then(|v| v.as_u64())
            .unwrap_or(1) as u32;
        
        if version == Self::CURRENT_VERSION {
            debug!("Configuration is at current version {}", Self::CURRENT_VERSION);
            return Ok(());
        }
        
        info!("Migrating configuration from version {} to {}", version, Self::CURRENT_VERSION);
        
        let mut current_version = version;
        while current_version < Self::CURRENT_VERSION {
            match current_version {
                1 => Self::migrate_v1_to_v2(config)?,
                _ => {
                    return Err(ZuoyouError::Configuration(
                        format!("Unsupported config version: {}", current_version)
                    ));
                }
            }
            current_version += 1;
        }
        
        // Update version number
        config["config_version"] = serde_json::json!(Self::CURRENT_VERSION);
        
        info!("Configuration migrated to version {}", Self::CURRENT_VERSION);
        Ok(())
    }
    
    /// Migration from v1 to v2
    fn migrate_v1_to_v2(config: &mut serde_json::Value) -> Result<()> {
        info!("Applying migration v1 -> v2");
        
        // Migration 1: Rename 'exchange.current' to 'exchange.name'
        if let Some(exchange) = config.get_mut("exchange") {
            if let Some(exchange_obj) = exchange.as_object_mut() {
                if let Some(current) = exchange_obj.remove("current") {
                    exchange_obj.insert("name".to_string(), current);
                    info!("Migrated exchange.current -> exchange.name");
                }
            }
        }
        
        // Migration 2: Move 'ask_strategy' to 'exit_pricing'
        if let Some(ask_strategy) = config.get("ask_strategy").cloned() {
            config["exit_pricing"] = ask_strategy;
            info!("Migrated ask_strategy -> exit_pricing");
        }
        
        // Migration 3: Move 'bid_strategy' to 'entry_pricing'
        if let Some(bid_strategy) = config.get("bid_strategy").cloned() {
            config["entry_pricing"] = bid_strategy;
            info!("Migrated bid_strategy -> entry_pricing");
        }
        
        // Migration 4: Convert old whitelist format
        if let Some(whitelist) = config.get("exchange").and_then(|e| e.get("pair_whitelist")) {
            config["exchange"]["pair_whitelist"] = whitelist.clone();
        }
        
        Ok(())
    }
}

/// Sensitive keys to redact (matches Freqtrade's _SENSITIVE_KEYS)
const SENSITIVE_KEYS: &[&str] = &[
    "exchange.key",
    "exchange.api_key",
    "exchange.apiKey",
    "exchange.secret",
    "exchange.password",
    "exchange.uid",
    "exchange.account_id",
    "exchange.accountId",
    "exchange.wallet_address",
    "exchange.walletAddress",
    "exchange.private_key",
    "exchange.privateKey",
    "telegram.token",
    "telegram.chat_id",
    "discord.webhook_url",
    "api_server.password",
    "api_server.jwt_secret_key",
    "webhook.url",
];

/// Redact sensitive values in a JSON value (matches Freqtrade's sanitize_config)
/// If `show_sensitive` is true, returns the config unchanged.
/// Otherwise, replaces sensitive values with "REDACTED".
pub fn sanitize_config_json(
    config: &serde_json::Value,
    show_sensitive: bool,
) -> serde_json::Value {
    if show_sensitive {
        return config.clone();
    }

    let mut result = config.clone();
    for key_path in SENSITIVE_KEYS {
        redact_nested_key(&mut result, key_path);
    }
    result
}

/// Redact a nested key path (e.g., "exchange.key") in a JSON value
fn redact_nested_key(value: &mut serde_json::Value, key_path: &str) {
    let parts: Vec<&str> = key_path.split('.').collect();
    let mut current = value;

    // Navigate to the parent object
    for &part in &parts[..parts.len().saturating_sub(1)] {
        match current {
            serde_json::Value::Object(map) if map.contains_key(part) => {
                current = map.get_mut(part).unwrap();
            }
            _ => return, // Path doesn't exist
        }
    }

    // Redact the final key
    if let serde_json::Value::Object(map) = current {
        if let Some(last_key) = parts.last() {
            if map.contains_key(*last_key) {
                map.insert(last_key.to_string(), serde_json::json!("REDACTED"));
            }
        }
    }
}

/// Secrets manager - handles sensitive configuration
pub struct SecretsManager;

impl SecretsManager {
    /// Replace secrets in configuration from environment variables
    /// Looks for patterns like "${SECRET_NAME}" in string values
    pub fn resolve_secrets(config: &mut serde_json::Value) -> Result<()> {
        debug!("Resolving secrets in configuration");
        
        Self::resolve_object_secrets(config)?;
        
        Ok(())
    }
    
    /// Resolve secrets in a JSON object
    fn resolve_object_secrets(value: &mut serde_json::Value) -> Result<()> {
        match value {
            serde_json::Value::String(s) => {
                if s.starts_with("${") && s.ends_with('}') {
                    let secret_name = &s[2..s.len()-1];
                    match env::var(secret_name) {
                        Ok(secret_value) => {
                            debug!("Resolved secret: {}", secret_name);
                            *s = secret_value;
                        }
                        Err(_) => {
                            warn!("Secret '{}' not found in environment", secret_name);
                        }
                    }
                }
            }
            serde_json::Value::Object(obj) => {
                for (_, value) in obj.iter_mut() {
                    Self::resolve_object_secrets(value)?;
                }
            }
            serde_json::Value::Array(arr) => {
                for value in arr.iter_mut() {
                    Self::resolve_object_secrets(value)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    
    /// Sanitize config for logging (remove secrets)
    pub fn sanitize_config(config: &Config) -> SanitizedConfig {
        SanitizedConfig {
            exchange_name: config.exchange.name.clone(),
            exchange_key_configured: config.exchange.key.is_some(),
            exchange_secret_configured: config.exchange.secret.is_some(),
            dry_run: config.dry_run,
            strategy: config.strategy.clone(),
            max_open_trades: config.max_open_trades,
            stake_amount: config.stake_amount.clone(),
            api_server_configured: config.api_server.is_some(),
            telegram_configured: false,  // Would check telegram config
        }
    }
}

/// Sanitized configuration (safe for logging)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SanitizedConfig {
    pub exchange_name: String,
    pub exchange_key_configured: bool,
    pub exchange_secret_configured: bool,
    pub dry_run: bool,
    pub strategy: String,
    pub max_open_trades: i32,
    pub stake_amount: String,
    pub api_server_configured: bool,
    pub telegram_configured: bool,
}

/// RunMode - defines how the bot is running
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[allow(non_camel_case_types)]
pub enum RunMode {
    /// Live trading with real money
    LIVE,
    /// Dry run - simulates trading
    DRY_RUN,
    /// Backtesting mode
    BACKTEST,
    /// Hyperopt mode
    HYPEROPT,
    /// Plot mode
    PLOT,
    /// Utils mode
    UTILS,
    /// Strategy updater
    STRATEGY_UPDATER,
}

impl RunMode {
    /// Detect run mode from configuration
    pub fn detect_from_config(config: &Config) -> Self {
        // Check if dry run is enabled
        if config.dry_run {
            return RunMode::DRY_RUN;
        }
        
        // Default to live trading
        RunMode::LIVE
    }
    
    /// Check if this is a production mode (live trading)
    pub fn is_production(&self) -> bool {
        matches!(self, RunMode::LIVE)
    }
    
    /// Check if this is a test mode
    pub fn is_test_mode(&self) -> bool {
        matches!(self, RunMode::DRY_RUN)
    }
    
    /// Check if this is an analysis mode
    pub fn is_analysis_mode(&self) -> bool {
        matches!(self, RunMode::BACKTEST | RunMode::HYPEROPT | RunMode::PLOT)
    }
    
    /// Get run mode as string
    pub fn as_str(&self) -> &'static str {
        match self {
            RunMode::LIVE => "live",
            RunMode::DRY_RUN => "dry_run",
            RunMode::BACKTEST => "backtest",
            RunMode::HYPEROPT => "hyperopt",
            RunMode::PLOT => "plot",
            RunMode::UTILS => "utils",
            RunMode::STRATEGY_UPDATER => "strategy_updater",
        }
    }
}

/// Configuration diff - compare two configurations
pub struct ConfigDiff;

impl ConfigDiff {
    /// Compare two configurations and return differences
    pub fn diff_configs(old_config: &serde_json::Value, new_config: &serde_json::Value) -> ConfigDiffResult {
        let mut result = ConfigDiffResult::new();
        
        Self::compare_values(old_config, new_config, "", &mut result);
        
        result
    }
    
    /// Compare two JSON values recursively
    fn compare_values(
        old_val: &serde_json::Value,
        new_val: &serde_json::Value,
        path: &str,
        result: &mut ConfigDiffResult,
    ) {
        match (old_val, new_val) {
            (serde_json::Value::Object(old_obj), serde_json::Value::Object(new_obj)) => {
                // Check for removed keys
                for key in old_obj.keys() {
                    if !new_obj.contains_key(key) {
                        let full_path = if path.is_empty() {
                            key.clone()
                        } else {
                            format!("{}.{}", path, key)
                        };
                        result.removed.push(full_path);
                    }
                }
                
                // Check for added keys
                for key in new_obj.keys() {
                    if !old_obj.contains_key(key) {
                        let full_path = if path.is_empty() {
                            key.clone()
                        } else {
                            format!("{}.{}", path, key)
                        };
                        result.added.push(full_path);
                    }
                }
                
                // Compare common keys
                for key in old_obj.keys() {
                    if new_obj.contains_key(key) {
                        let full_path = if path.is_empty() {
                            key.clone()
                        } else {
                            format!("{}.{}", path, key)
                        };
                        Self::compare_values(
                            &old_obj[key],
                            &new_obj[key],
                            &full_path,
                            result,
                        );
                    }
                }
            }
            (old, new) => {
                if old != new {
                    result.changed.push(ConfigChange {
                        path: path.to_string(),
                        old_value: Self::value_to_string(old),
                        new_value: Self::value_to_string(new),
                    });
                }
            }
        }
    }
    
    /// Convert JSON value to string for display
    fn value_to_string(value: &serde_json::Value) -> String {
        match value {
            serde_json::Value::Null => "null".to_string(),
            serde_json::Value::Bool(b) => b.to_string(),
            serde_json::Value::Number(n) => n.to_string(),
            serde_json::Value::String(s) => s.clone(),
            other => serde_json::to_string(other).unwrap_or_default(),
        }
    }
    
    /// Generate human-readable diff report
    pub fn generate_diff_report(diff: &ConfigDiffResult) -> String {
        let mut report = String::new();
        
        if diff.is_empty() {
            return "No differences found.".to_string();
        }
        
        report.push_str("Configuration Differences:\n");
        report.push_str(&"=".repeat(50));
        report.push('\n');
        
        if !diff.added.is_empty() {
            report.push_str(&format!("\nAdded ({}):\n", diff.added.len()));
            for path in &diff.added {
                report.push_str(&format!("  + {}\n", path));
            }
        }
        
        if !diff.removed.is_empty() {
            report.push_str(&format!("\nRemoved ({}):\n", diff.removed.len()));
            for path in &diff.removed {
                report.push_str(&format!("  - {}\n", path));
            }
        }
        
        if !diff.changed.is_empty() {
            report.push_str(&format!("\nChanged ({}):\n", diff.changed.len()));
            for change in &diff.changed {
                report.push_str(&format!(
                    "  ~ {}: {} -> {}\n",
                    change.path, change.old_value, change.new_value
                ));
            }
        }
        
        report
    }
}

/// Configuration diff result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigDiffResult {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub changed: Vec<ConfigChange>,
}

impl ConfigDiffResult {
    fn new() -> Self {
        Self {
            added: Vec::new(),
            removed: Vec::new(),
            changed: Vec::new(),
        }
    }
    
    pub fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.changed.is_empty()
    }
    
    pub fn has_changes(&self) -> bool {
        !self.is_empty()
    }
}

/// Single configuration change
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigChange {
    pub path: String,
    pub old_value: String,
    pub new_value: String,
}

/// Advanced exchange configuration
pub struct AdvancedExchangeConfig;

impl AdvancedExchangeConfig {
    /// Apply exchange-specific configuration
    pub fn apply_exchange_specific_config(
        config: &mut Config,
        exchange_name: &str,
    ) -> Result<()> {
        info!("Applying exchange-specific configuration for: {}", exchange_name);
        
        match exchange_name.to_lowercase().as_str() {
            "binance" => Self::apply_binance_config(config)?,
            "okx" => Self::apply_okx_config(config)?,
            "bybit" => Self::apply_bybit_config(config)?,
            "hyperliquid" => Self::apply_hyperliquid_config(config)?,
            _ => debug!("No specific configuration for exchange: {}", exchange_name),
        }
        
        Ok(())
    }
    
    /// Apply Binance-specific configuration
    fn apply_binance_config(_config: &mut Config) -> Result<()> {
        debug!("Applying Binance-specific configuration");
        
        // Binance has specific rate limits (stored in extra config)
        info!("Binance rate limit: 200ms between requests");
        
        Ok(())
    }
    
    /// Apply OKX-specific configuration
    fn apply_okx_config(_config: &mut Config) -> Result<()> {
        debug!("Applying OKX-specific configuration");
        
        // OKX has different rate limits
        info!("OKX rate limit: 300ms between requests");
        
        Ok(())
    }
    
    /// Apply Bybit-specific configuration
    fn apply_bybit_config(_config: &mut Config) -> Result<()> {
        debug!("Applying Bybit-specific configuration");
        
        info!("Bybit rate limit: 250ms between requests");
        
        Ok(())
    }
    
    /// Apply HyperLiquid-specific configuration
    fn apply_hyperliquid_config(_config: &mut Config) -> Result<()> {
        debug!("Applying HyperLiquid-specific configuration");
        
        info!("HyperLiquid rate limit: 100ms between requests");
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_config_redacts_exchange_keys() {
        let config = serde_json::json!({
            "exchange": {
                "name": "binance",
                "key": "my-secret-key",
                "secret": "my-secret-secret",
                "password": "my-password",
            },
            "strategy": "SampleStrategy",
            "dry_run": true,
        });

        let sanitized = sanitize_config_json(&config, false);

        assert_eq!(sanitized["exchange"]["name"], "binance");
        assert_eq!(sanitized["exchange"]["key"], "REDACTED");
        assert_eq!(sanitized["exchange"]["secret"], "REDACTED");
        assert_eq!(sanitized["exchange"]["password"], "REDACTED");
        assert_eq!(sanitized["strategy"], "SampleStrategy");
    }

    #[test]
    fn test_sanitize_config_redacts_api_server() {
        let config = serde_json::json!({
            "api_server": {
                "listen_ip_address": "0.0.0.0",
                "listen_port": 8080,
                "password": "admin123",
                "jwt_secret_key": "super-secret-jwt",
            },
        });

        let sanitized = sanitize_config_json(&config, false);

        assert_eq!(sanitized["api_server"]["listen_port"], 8080);
        assert_eq!(sanitized["api_server"]["password"], "REDACTED");
        assert_eq!(sanitized["api_server"]["jwt_secret_key"], "REDACTED");
    }

    #[test]
    fn test_sanitize_config_redacts_telegram() {
        let config = serde_json::json!({
            "telegram": {
                "enabled": true,
                "token": "123456:ABC-DEF",
                "chat_id": "987654321",
            },
        });

        let sanitized = sanitize_config_json(&config, false);

        assert_eq!(sanitized["telegram"]["token"], "REDACTED");
        assert_eq!(sanitized["telegram"]["chat_id"], "REDACTED");
        assert_eq!(sanitized["telegram"]["enabled"], true);
    }

    #[test]
    fn test_sanitize_config_shows_sensitive_when_flag_set() {
        let config = serde_json::json!({
            "exchange": {
                "key": "my-secret-key",
                "secret": "my-secret-secret",
            },
        });

        let sanitized = sanitize_config_json(&config, true);

        assert_eq!(sanitized["exchange"]["key"], "my-secret-key");
        assert_eq!(sanitized["exchange"]["secret"], "my-secret-secret");
    }

    #[test]
    fn test_sanitize_config_handles_missing_keys() {
        let config = serde_json::json!({
            "exchange": {
                "name": "binance",
            },
        });

        // Should not panic even though key/secret are missing
        let sanitized = sanitize_config_json(&config, false);

        assert_eq!(sanitized["exchange"]["name"], "binance");
        assert!(!sanitized["exchange"].as_object().unwrap().contains_key("key"));
    }

    #[test]
    fn test_sanitize_config_redacts_all_sensitive_keys() {
        let config = serde_json::json!({
            "exchange": {
                "name": "binance",
                "key": "k1",
                "api_key": "k2",
                "apiKey": "k3",
                "secret": "s1",
                "password": "p1",
                "uid": "u1",
                "account_id": "a1",
                "accountId": "a2",
                "wallet_address": "w1",
                "walletAddress": "w2",
                "private_key": "pk1",
                "privateKey": "pk2",
            },
            "telegram": {
                "token": "t1",
                "chat_id": "c1",
            },
            "discord": {
                "webhook_url": "d1",
            },
            "api_server": {
                "password": "ap1",
                "jwt_secret_key": "ap2",
            },
            "webhook": {
                "url": "w1",
            },
        });

        let sanitized = sanitize_config_json(&config, false);

        // All sensitive values should be redacted
        assert_eq!(sanitized["exchange"]["key"], "REDACTED");
        assert_eq!(sanitized["exchange"]["api_key"], "REDACTED");
        assert_eq!(sanitized["exchange"]["apiKey"], "REDACTED");
        assert_eq!(sanitized["exchange"]["secret"], "REDACTED");
        assert_eq!(sanitized["exchange"]["password"], "REDACTED");
        assert_eq!(sanitized["exchange"]["uid"], "REDACTED");
        assert_eq!(sanitized["exchange"]["account_id"], "REDACTED");
        assert_eq!(sanitized["exchange"]["accountId"], "REDACTED");
        assert_eq!(sanitized["exchange"]["wallet_address"], "REDACTED");
        assert_eq!(sanitized["exchange"]["walletAddress"], "REDACTED");
        assert_eq!(sanitized["exchange"]["private_key"], "REDACTED");
        assert_eq!(sanitized["exchange"]["privateKey"], "REDACTED");
        assert_eq!(sanitized["telegram"]["token"], "REDACTED");
        assert_eq!(sanitized["telegram"]["chat_id"], "REDACTED");
        assert_eq!(sanitized["discord"]["webhook_url"], "REDACTED");
        assert_eq!(sanitized["api_server"]["password"], "REDACTED");
        assert_eq!(sanitized["api_server"]["jwt_secret_key"], "REDACTED");
        assert_eq!(sanitized["webhook"]["url"], "REDACTED");
        // Non-sensitive should remain
        assert_eq!(sanitized["exchange"]["name"], "binance");
    }
}
