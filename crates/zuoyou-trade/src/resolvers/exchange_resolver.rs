/// Exchange Resolver
/// 
/// Resolves and creates exchange instances based on configuration

use crate::config::types::ExchangeConfig;
use crate::exchange::CcxtAdapter;
use crate::errors::{Result, ZuoyouError};
use std::collections::HashMap;
use std::sync::Arc;

/// Exchange resolver for creating exchange instances
pub struct ExchangeResolver;

impl ExchangeResolver {
    /// Create a new exchange instance from configuration
    pub async fn resolve(config: &ExchangeConfig) -> Result<Arc<CcxtAdapter>> {
        let supported_exchanges = vec![
            "binance", "bybit", "okx", "gate", "bitget",
        ];
        
        if !supported_exchanges.contains(&config.name.as_str()) {
            return Err(ZuoyouError::Configuration(
                format!("Exchange '{}' is not supported. Supported: {:?}", 
                    config.name, supported_exchanges)
            ));
        }
        
        let mut adapter = CcxtAdapter::from_name(config.clone())?;
        adapter.initialize().await?;
        
        Ok(Arc::new(adapter))
    }
    
    /// Get list of supported exchanges
    pub fn supported_exchanges() -> Vec<&'static str> {
        vec![
            "binance", "bybit", "okx", "gate", "bitget",
        ]
    }
    
    /// Check if exchange is supported
    pub fn is_supported(exchange_name: &str) -> bool {
        Self::supported_exchanges().contains(&exchange_name)
    }
    
    /// Get exchange info
    pub fn get_exchange_info(exchange_name: &str) -> Option<ExchangeInfo> {
        match exchange_name {
            "binance" => Some(ExchangeInfo {
                name: "binance",
                display_name: "Binance",
                supports_spot: true,
                supports_futures: true,
                supports_margin: true,
                requires_api_key: false,
            }),
            "bybit" => Some(ExchangeInfo {
                name: "bybit",
                display_name: "Bybit",
                supports_spot: true,
                supports_futures: true,
                supports_margin: false,
                requires_api_key: false,
            }),
            "okx" => Some(ExchangeInfo {
                name: "okx",
                display_name: "OKX",
                supports_spot: true,
                supports_futures: true,
                supports_margin: true,
                requires_api_key: false,
            }),
            "gate" => Some(ExchangeInfo {
                name: "gate",
                display_name: "Gate.io",
                supports_spot: true,
                supports_futures: true,
                supports_margin: false,
                requires_api_key: false,
            }),
            "bitget" => Some(ExchangeInfo {
                name: "bitget",
                display_name: "Bitget",
                supports_spot: true,
                supports_futures: true,
                supports_margin: false,
                requires_api_key: false,
            }),
            _ => None,
        }
    }
    
    /// Validate exchange configuration
    pub fn validate_config(config: &ExchangeConfig, trading_mode: &str) -> Result<()> {
        // Check if exchange is supported
        if !Self::is_supported(&config.name) {
            return Err(ZuoyouError::Configuration(
                format!("Exchange '{}' is not supported", config.name)
            ));
        }
        
        // Validate trading mode
        let info = Self::get_exchange_info(&config.name)
            .ok_or_else(|| ZuoyouError::Configuration(
                format!("Exchange info not found for {}", config.name)
            ))?;
        
        if trading_mode == "futures" && !info.supports_futures {
            return Err(ZuoyouError::Configuration(
                format!("Exchange {} does not support futures trading", config.name)
            ));
        }
        
        if trading_mode == "margin" && !info.supports_margin {
            return Err(ZuoyouError::Configuration(
                format!("Exchange {} does not support margin trading", config.name)
            ));
        }
        
        Ok(())
    }
}

/// Exchange information
#[derive(Debug, Clone)]
pub struct ExchangeInfo {
    pub name: &'static str,
    pub display_name: &'static str,
    pub supports_spot: bool,
    pub supports_futures: bool,
    pub supports_margin: bool,
    pub requires_api_key: bool,
}

/// Exchange registry for managing multiple exchange instances
pub struct ExchangeRegistry {
    exchanges: HashMap<String, Arc<CcxtAdapter>>,
}

impl ExchangeRegistry {
    /// Create new registry
    pub fn new() -> Self {
        Self {
            exchanges: HashMap::new(),
        }
    }
    
    /// Register an exchange
    pub fn register(&mut self, name: String, exchange: Arc<CcxtAdapter>) {
        self.exchanges.insert(name, exchange);
    }
    
    /// Get an exchange by name
    pub fn get(&self, name: &str) -> Option<Arc<CcxtAdapter>> {
        self.exchanges.get(name).cloned()
    }
    
    /// Check if exchange is registered
    pub fn contains(&self, name: &str) -> bool {
        self.exchanges.contains_key(name)
    }
    
    /// Remove an exchange
    pub fn remove(&mut self, name: &str) -> Option<Arc<CcxtAdapter>> {
        self.exchanges.remove(name)
    }
    
    /// Get all registered exchange names
    pub fn list(&self) -> Vec<String> {
        self.exchanges.keys().cloned().collect()
    }
    
    /// Clear all exchanges
    pub fn clear(&mut self) {
        self.exchanges.clear();
    }
}

impl Default for ExchangeRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_supported() {
        assert!(ExchangeResolver::is_supported("binance"));
        assert!(ExchangeResolver::is_supported("bybit"));
        assert!(!ExchangeResolver::is_supported("unknown"));
    }

    #[test]
    fn test_get_exchange_info() {
        let info = ExchangeResolver::get_exchange_info("binance").unwrap();
        assert_eq!(info.name, "binance");
        assert!(info.supports_spot);
        assert!(info.supports_futures);
    }

    #[test]
    fn test_exchange_registry() {
        let mut registry = ExchangeRegistry::new();
        assert!(registry.list().is_empty());
    }
}
