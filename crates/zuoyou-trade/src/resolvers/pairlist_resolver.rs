/// Pairlist Resolver
/// 
/// Resolves and creates pairlist handler instances

use crate::errors::{Result, ZuoyouError};
use crate::plugins::pairlist::ipairlist::IPairList;
use crate::config::types::PairListConfig;

/// Pairlist resolver
pub struct PairlistResolver;

impl PairlistResolver {
    /// Resolve pairlist from configuration
    pub fn resolve(config: &PairListConfig) -> Result<Box<dyn IPairList>> {
        match config.method.as_str() {
            "StaticPairList" => {
                // Return static pairlist handler
                Err(ZuoyouError::Configuration(
                    "StaticPairList not yet implemented".to_string()
                ))
            }
            "VolumePairList" => {
                Err(ZuoyouError::Configuration(
                    "VolumePairList not yet implemented".to_string()
                ))
            }
            "PriceFilter" => {
                Err(ZuoyouError::Configuration(
                    "PriceFilter not yet implemented".to_string()
                ))
            }
            _ => Err(ZuoyouError::Configuration(
                format!("Unknown pairlist method: {}", config.method)
            ))
        }
    }
    
    /// Get available pairlist methods
    pub fn available_methods() -> Vec<&'static str> {
        vec![
            "StaticPairList",
            "VolumePairList",
            "PriceFilter",
            "AgeFilter",
            "OffsetFilter",
            "PerformanceFilter",
            "PrecisionFilter",
            "ShuffleFilter",
            "SpreadFilter",
            "VolatilityFilter",
            "RangeStabilityFilter",
            "PercentChangePairList",
        ]
    }
    
    /// Check if method is available
    pub fn is_available(method: &str) -> bool {
        Self::available_methods().contains(&method)
    }
}
