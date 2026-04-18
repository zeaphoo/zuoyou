/// Protection Resolver
/// 
/// Resolves and creates protection handler instances

use crate::errors::{Result, ZuoyouError};
use crate::plugins::protection::iprotection::IProtection;

/// Protection resolver
pub struct ProtectionResolver;

impl ProtectionResolver {
    /// Resolve protection from name
    pub fn resolve(name: &str) -> Result<Box<dyn IProtection>> {
        match name {
            "CooldownPeriod" => {
                Err(ZuoyouError::Configuration(
                    "CooldownPeriod not yet implemented".to_string()
                ))
            }
            "StoplossGuard" => {
                Err(ZuoyouError::Configuration(
                    "StoplossGuard not yet implemented".to_string()
                ))
            }
            "LowProfitPairs" => {
                Err(ZuoyouError::Configuration(
                    "LowProfitPairs not yet implemented".to_string()
                ))
            }
            "MaxDrawdown" => {
                Err(ZuoyouError::Configuration(
                    "MaxDrawdown not yet implemented".to_string()
                ))
            }
            _ => Err(ZuoyouError::Configuration(
                format!("Unknown protection: {}", name)
            ))
        }
    }
    
    /// Get available protections
    pub fn available_protections() -> Vec<&'static str> {
        vec![
            "CooldownPeriod",
            "StoplossGuard",
            "LowProfitPairs",
            "MaxDrawdown",
        ]
    }
    
    /// Check if protection is available
    pub fn is_available(name: &str) -> bool {
        Self::available_protections().contains(&name)
    }
}
