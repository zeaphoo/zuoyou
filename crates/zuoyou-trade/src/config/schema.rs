use crate::errors::Result;

/// Configuration schema validator
pub struct ConfigValidator;

impl ConfigValidator {
    /// Validate configuration
    pub fn validate_config(config: &serde_json::Value) -> Result<Vec<String>> {
        let mut errors = Vec::new();
        
        // Validate required fields
        if config.get("exchange").is_none() {
            errors.push("Missing 'exchange' configuration".to_string());
        }
        
        if config.get("strategy").is_none() {
            errors.push("Missing 'strategy' configuration".to_string());
        }
        
        // Validate exchange config
        if let Some(exchange) = config.get("exchange") {
            if let Some(exchange_map) = exchange.as_object() {
                if exchange_map.get("name").is_none() {
                    errors.push("Missing exchange 'name'".to_string());
                }
            }
        }
        
        // Validate stake_amount
        if let Some(stake_amount) = config.get("stake_amount") {
            if let Some(amount) = stake_amount.as_f64() {
                if amount <= 0.0 && stake_amount.as_str() != Some("unlimited") {
                    errors.push("Invalid 'stake_amount'".to_string());
                }
            }
        }
        
        // Validate max_open_trades
        if let Some(max_open) = config.get("max_open_trades") {
            if let Some(max) = max_open.as_i64() {
                if max < 0 {
                    errors.push("Invalid 'max_open_trades'".to_string());
                }
            }
        }
        
        // Validate stoploss
        if let Some(stoploss) = config.get("stoploss") {
            if let Some(stop) = stoploss.as_f64() {
                if stop > 0.0 {
                    errors.push("'stoploss' must be negative".to_string());
                }
            }
        }
        
        // Validate timeframe
        if let Some(timeframe) = config.get("timeframe") {
            if let Some(tf) = timeframe.as_str() {
                if !Self::is_valid_timeframe(tf) {
                    errors.push(format!("Invalid timeframe: {}", tf));
                }
            }
        }
        
        // Validate pairlists
        if let Some(pairlists) = config.get("pairlists") {
            if let Some(lists) = pairlists.as_array() {
                for (i, pairlist) in lists.iter().enumerate() {
                    if pairlist.get("method").is_none() {
                        errors.push(format!("Pairlist {} missing 'method'", i));
                    }
                }
            }
        }
        
        if errors.is_empty() {
            Ok(vec![])
        } else {
            Err(format!("Configuration validation failed: {:?}", errors).into())
        }
    }
    
    /// Check if timeframe is valid
    fn is_valid_timeframe(timeframe: &str) -> bool {
        let valid_timeframes = [
            "1m", "3m", "5m", "15m", "30m",
            "1h", "2h", "4h", "6h", "8h", "12h",
            "1d", "3d", "1w", "1M"
        ];
        valid_timeframes.contains(&timeframe)
    }
}

/// Configuration builder with validation
pub struct ConfigBuilder {
    config: serde_json::Map<String, serde_json::Value>,
}

impl ConfigBuilder {
    pub fn new() -> Self {
        Self {
            config: serde_json::Map::new(),
        }
    }
    
    pub fn set_value(&mut self, key: &str, value: serde_json::Value) -> &mut Self {
        self.config.insert(key.to_string(), value);
        self
    }
    
    pub fn build(&self) -> Result<serde_json::Value> {
        let config = serde_json::Value::Object(self.config.clone());
        
        // Validate
        ConfigValidator::validate_config(&config)?;
        
        Ok(config)
    }
}

/// Configuration resolver
pub struct ConfigResolver;

impl ConfigResolver {
    /// Merge multiple configurations
    pub fn merge_configs(configs: Vec<serde_json::Value>) -> serde_json::Value {
        let mut merged = serde_json::Map::new();
        
        for config in configs {
            if let Some(obj) = config.as_object() {
                for (key, value) in obj {
                    merged.insert(key.clone(), value.clone());
                }
            }
        }
        
        serde_json::Value::Object(merged)
    }
    
    /// Load configuration from environment variables
    pub fn load_from_env(config: &mut serde_json::Value) {
        if let Some(obj) = config.as_object_mut() {
            // Check for common environment variable overrides
            if let Ok(dry_run) = std::env::var("ZUOYOU_DRY_RUN") {
                obj.insert("dry_run".to_string(), serde_json::json!(dry_run == "true"));
            }
            
            if let Ok(strategy) = std::env::var("ZUOYOU_STRATEGY") {
                obj.insert("strategy".to_string(), serde_json::json!(strategy));
            }
            
            if let Ok(timeframe) = std::env::var("ZUOYOU_TIMEFRAME") {
                obj.insert("timeframe".to_string(), serde_json::json!(timeframe));
            }
        }
    }
    
    /// Apply defaults for missing values
    pub fn apply_defaults(config: &mut serde_json::Value) {
        if let Some(obj) = config.as_object_mut() {
            if !obj.contains_key("max_open_trades") {
                obj.insert("max_open_trades".to_string(), serde_json::json!(3));
            }
            
            if !obj.contains_key("stake_amount") {
                obj.insert("stake_amount".to_string(), serde_json::json!("unlimited"));
            }
            
            if !obj.contains_key("dry_run") {
                obj.insert("dry_run".to_string(), serde_json::json!(true));
            }
            
            if !obj.contains_key("dry_run_wallet") {
                obj.insert("dry_run_wallet".to_string(), serde_json::json!(1000.0));
            }
            
            if !obj.contains_key("timeframe") {
                obj.insert("timeframe".to_string(), serde_json::json!("5m"));
            }
        }
    }
}

/// Strategy resolver
pub struct StrategyResolver;

impl StrategyResolver {
    /// Find and load strategy
    pub fn resolve_strategy(strategy_name: &str, strategy_path: &str) -> Result<String> {
        // Search in strategy path
        let path = std::path::Path::new(strategy_path);
        
        if !path.exists() {
            return Err(format!("Strategy path not found: {}", strategy_path).into());
        }
        
        // Search for strategy file
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_file() {
                if let Some(filename) = path.file_name() {
                    if filename.to_string_lossy().contains(strategy_name) {
                        return std::fs::read_to_string(&path)
                            .map_err(|e| format!("Failed to read strategy file: {}", e).into());
                    }
                }
            }
        }
        
        Err(format!("Strategy '{}' not found in {}", strategy_name, strategy_path).into())
    }
    
    /// List available strategies
    pub fn list_strategies(strategy_path: &str) -> Result<Vec<String>> {
        let mut strategies = Vec::new();
        let path = std::path::Path::new(strategy_path);
        
        if !path.exists() {
            return Ok(strategies);
        }
        
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_file() {
                if let Some(filename) = path.file_name() {
                    let name = filename.to_string_lossy().to_string();
                    if name.ends_with(".rs") || name.ends_with(".py") {
                        strategies.push(name);
                    }
                }
            }
        }
        
        Ok(strategies)
    }
}

/// Exchange resolver
pub struct ExchangeResolver;

impl ExchangeResolver {
    /// Validate exchange configuration
    pub fn validate_exchange_config(config: &serde_json::Value) -> Result<()> {
        if config.get("name").is_none() {
            return Err("Exchange name is required".into());
        }
        
        if config.get("key").is_some() && config.get("secret").is_none() {
            return Err("Exchange secret is required when key is provided".into());
        }
        
        Ok(())
    }
    
    /// Get supported exchanges
    pub fn get_supported_exchanges() -> Vec<&'static str> {
        vec![
            "binance",
            "bybit",
            "okx",
            "kraken",
            "gate",
            "bitget",
            "kucoin",
            "htx",
        ]
    }
}
