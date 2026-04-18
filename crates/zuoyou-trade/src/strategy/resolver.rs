use crate::strategy::IStrategy;
use crate::strategy::SampleStrategy;
use crate::errors::{ZuoyouError, Result};

/// Strategy resolver - loads strategies by name
pub struct StrategyResolver;

impl StrategyResolver {
    /// Load strategy by name
    pub fn load_strategy(name: &str) -> Result<Box<dyn IStrategy>> {
        match name {
            "SampleStrategy" => Ok(Box::new(SampleStrategy::new())),
            _ => Err(ZuoyouError::Strategy(
                format!("Unknown strategy: {}. Available strategies: SampleStrategy", name)
            )),
        }
    }
    
    /// List available strategies
    pub fn list_strategies() -> Vec<&'static str> {
        vec!["SampleStrategy"]
    }
    
    /// Check if strategy exists
    pub fn strategy_exists(name: &str) -> bool {
        Self::list_strategies().contains(&name)
    }
}
