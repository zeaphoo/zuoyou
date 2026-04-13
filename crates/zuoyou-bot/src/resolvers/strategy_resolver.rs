/// Strategy Resolver
/// 
/// Resolves and loads strategy implementations

use crate::errors::{Result, ZuoyouError};
use crate::strategy::interface::IStrategy;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Strategy resolver for loading strategies
pub struct StrategyResolver;

impl StrategyResolver {
    /// Load a strategy by name
    pub fn load_strategy(name: &str, strategy_path: Option<&Path>) -> Result<Box<dyn IStrategy>> {
        // Look for strategy in default locations
        let search_paths = if let Some(path) = strategy_path {
            vec![path.to_path_buf()]
        } else {
            vec![
                PathBuf::from("user_data/strategies"),
                PathBuf::from("strategies"),
            ]
        };
        
        for path in &search_paths {
            if let Ok(strategy) = Self::try_load_from_path(name, path) {
                return Ok(strategy);
            }
        }
        
        Err(ZuoyouError::Configuration(
            format!("Strategy '{}' not found in search paths: {:?}", name, search_paths)
        ))
    }
    
    /// Try to load strategy from a specific path
    fn try_load_from_path(_name: &str, path: &Path) -> Result<Box<dyn IStrategy>> {
        if !path.exists() {
            return Err(ZuoyouError::Configuration(
                format!("Strategy path does not exist: {}", path.display())
            ));
        }
        
        // For now, return a placeholder
        // In real implementation, this would dynamically load Rust strategies
        // or interface with Python strategies
        Err(ZuoyouError::Configuration(
            "Dynamic strategy loading not yet implemented".to_string()
        ))
    }
    
    /// Search for strategies in a directory
    pub fn search_strategies(path: &Path, recursive: bool) -> Result<Vec<StrategyInfo>> {
        let mut strategies = vec![];
        
        if !path.exists() {
            return Ok(strategies);
        }
        
        let entries = std::fs::read_dir(path)?;
        
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_file() {
                // Check if it's a strategy file
                if let Some(ext) = path.extension() {
                    if ext == "rs" || ext == "py" {
                        if let Some(name) = path.file_stem() {
                            strategies.push(StrategyInfo {
                                name: name.to_string_lossy().to_string(),
                                path: path.clone(),
                                strategy_type: if ext == "rs" { 
                                    StrategyType::Rust 
                                } else { 
                                    StrategyType::Python 
                                },
                            });
                        }
                    }
                }
            } else if recursive && path.is_dir() {
                // Recursively search subdirectories
                let sub_strategies = Self::search_strategies(&path, true)?;
                strategies.extend(sub_strategies);
            }
        }
        
        Ok(strategies)
    }
    
    /// Get list of available strategies
    pub fn list_available_strategies(strategy_path: Option<&Path>) -> Vec<String> {
        let search_paths = if let Some(path) = strategy_path {
            vec![path.to_path_buf()]
        } else {
            vec![
                PathBuf::from("user_data/strategies"),
                PathBuf::from("strategies"),
            ]
        };
        
        let mut names = vec![];
        
        for path in &search_paths {
            if let Ok(strategies) = Self::search_strategies(path, true) {
                for strategy in strategies {
                    names.push(strategy.name);
                }
            }
        }
        
        names.sort();
        names.dedup();
        names
    }
    
    /// Validate strategy name
    pub fn validate_strategy_name(name: &str) -> Result<()> {
        if name.is_empty() {
            return Err(ZuoyouError::Configuration(
                "Strategy name cannot be empty".to_string()
            ));
        }
        
        // Check for valid identifier characters
        let first_char = name.chars().next().unwrap();
        if !first_char.is_alphabetic() && first_char != '_' {
            return Err(ZuoyouError::Configuration(
                format!("Strategy name must start with a letter or underscore: {}", name)
            ));
        }
        
        if !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
            return Err(ZuoyouError::Configuration(
                format!("Strategy name can only contain letters, numbers, and underscores: {}", name)
            ));
        }
        
        Ok(())
    }
}

/// Strategy information
#[derive(Debug, Clone)]
pub struct StrategyInfo {
    pub name: String,
    pub path: PathBuf,
    pub strategy_type: StrategyType,
}

/// Strategy type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrategyType {
    Rust,
    Python,
}

/// Strategy registry
pub struct StrategyRegistry {
    strategies: HashMap<String, Box<dyn IStrategy>>,
}

impl StrategyRegistry {
    /// Create new registry
    pub fn new() -> Self {
        Self {
            strategies: HashMap::new(),
        }
    }
    
    /// Register a strategy
    pub fn register(&mut self, name: String, strategy: Box<dyn IStrategy>) {
        self.strategies.insert(name, strategy);
    }
    
    /// Get a strategy
    pub fn get(&self, name: &str) -> Option<&dyn IStrategy> {
        self.strategies.get(name).map(|s| s.as_ref())
    }
    
    /// Check if strategy exists
    pub fn contains(&self, name: &str) -> bool {
        self.strategies.contains_key(name)
    }
    
    /// Remove a strategy
    pub fn remove(&mut self, name: &str) -> Option<Box<dyn IStrategy>> {
        self.strategies.remove(name)
    }
    
    /// List all registered strategies
    pub fn list(&self) -> Vec<String> {
        self.strategies.keys().cloned().collect()
    }
    
    /// Clear all strategies
    pub fn clear(&mut self) {
        self.strategies.clear();
    }
}

impl Default for StrategyRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_strategy_name() {
        assert!(StrategyResolver::validate_strategy_name("MyStrategy").is_ok());
        assert!(StrategyResolver::validate_strategy_name("my_strategy").is_ok());
        assert!(StrategyResolver::validate_strategy_name("_private").is_ok());
        assert!(StrategyResolver::validate_strategy_name("").is_err());
        assert!(StrategyResolver::validate_strategy_name("123abc").is_err());
        assert!(StrategyResolver::validate_strategy_name("my-strategy").is_err());
    }

    #[test]
    fn test_strategy_registry() {
        let mut registry = StrategyRegistry::new();
        assert!(registry.list().is_empty());
    }
}
