use crate::errors::Result;

/// Legacy PairListGenerator trait for backward compatibility
pub trait PairListGenerator: Send + Sync {
    /// Get the name of this pairlist generator
    fn name(&self) -> &str;
    
    /// Generate pairlist
    fn generate(&self, pairs: &[String]) -> Result<Vec<String>>;
    
    /// Filter pairs
    fn filter(&self, pairs: &[String]) -> Result<Vec<String>>;
}
