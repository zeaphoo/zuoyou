use crate::errors::Result;
use serde::{Deserialize, Serialize};

/// IPairList interface - complete pairlist interface definition
#[async_trait::async_trait]
pub trait IPairList: Send + Sync {
    /// Get the name of this pairlist
    fn name(&self) -> &str;
    
    /// Generate pairlist from available pairs
    fn generate_pairlist(&self, available_pairs: &[String]) -> Result<Vec<String>>;
    
    /// Filter pairlist
    fn filter_pairlist(&self, pairlist: &[String]) -> Result<Vec<String>>;
    
    /// Refresh pairlist (may fetch data from exchange)
    async fn refresh_pairlist(&self, available_pairs: &[String]) -> Result<Vec<String>>;
    
    /// Get configuration
    fn get_config(&self) -> PairListConfig;
    
    /// Validate configuration
    fn validate_config(&self) -> Result<()>;
}

/// Pairlist configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairListConfig {
    pub method: String,
    pub number_assets: Option<usize>,
    pub refresh_period: Option<u64>,
    pub sort_key: Option<String>,
    #[serde(flatten)]
    pub extra: std::collections::HashMap<String, serde_json::Value>,
}

/// Pairlist manager - manages the complete pairlist pipeline
pub struct CompletePairListManager {
    generators: Vec<Box<dyn IPairList>>,
    whitelist: Vec<String>,
    blacklist: Vec<String>,
    cached_pairlist: Vec<String>,
    last_refresh: Option<std::time::SystemTime>,
}

impl CompletePairListManager {
    pub fn new(whitelist: Vec<String>, blacklist: Vec<String>) -> Self {
        Self {
            generators: Vec::new(),
            whitelist,
            blacklist,
            cached_pairlist: Vec::new(),
            last_refresh: None,
        }
    }
    
    /// Add a pairlist generator
    pub fn add_generator(&mut self, generator: Box<dyn IPairList>) {
        self.generators.push(generator);
    }
    
    /// Refresh pairlist through the complete pipeline
    pub async fn refresh_pairlist(&mut self, available_pairs: &[String]) -> Result<Vec<String>> {
        let mut pairlist = if available_pairs.is_empty() {
            self.whitelist.clone()
        } else {
            available_pairs.to_vec()
        };
        
        // Apply all generators in order
        for generator in &self.generators {
            pairlist = generator.refresh_pairlist(&pairlist).await?;
        }
        
        // Apply blacklist
        pairlist = pairlist.into_iter()
            .filter(|pair| !self.blacklist.contains(pair))
            .collect();
        
        self.cached_pairlist = pairlist.clone();
        self.last_refresh = Some(std::time::SystemTime::now());
        
        Ok(pairlist)
    }
    
    /// Get cached pairlist
    pub fn get_pairlist(&self) -> &[String] {
        &self.cached_pairlist
    }
    
    /// Check if pairlist needs refresh
    pub fn needs_refresh(&self, max_age: std::time::Duration) -> bool {
        match self.last_refresh {
            Some(last) => last.elapsed().unwrap_or_default() > max_age,
            None => true,
        }
    }
    
    /// Get whitelist
    pub fn get_whitelist(&self) -> &[String] {
        &self.whitelist
    }
    
    /// Get blacklist
    pub fn get_blacklist(&self) -> &[String] {
        &self.blacklist
    }
}

/// Helper functions for pairlist operations
pub mod pairlist_helpers {
    use crate::errors::Result;
    
    /// Filter pairs by quote currency
    pub fn filter_by_quote_currency(pairs: &[String], quote_currency: &str) -> Result<Vec<String>> {
        let filtered = pairs.iter()
            .filter(|pair| pair.ends_with(&format!("/{}", quote_currency)))
            .cloned()
            .collect();
        Ok(filtered)
    }
    
    /// Filter pairs by base currency
    pub fn filter_by_base_currency(pairs: &[String], base_currency: &str) -> Result<Vec<String>> {
        let filtered = pairs.iter()
            .filter(|pair| pair.starts_with(&format!("{}/", base_currency)))
            .cloned()
            .collect();
        Ok(filtered)
    }
    
    /// Remove duplicates from pairlist
    pub fn remove_duplicates(pairs: &[String]) -> Vec<String> {
        let mut seen = std::collections::HashSet::new();
        pairs.iter()
            .filter(|pair| seen.insert((*pair).clone()))
            .cloned()
            .collect()
    }
    
    /// Sort pairs alphabetically
    pub fn sort_pairs(pairs: &mut [String]) {
        pairs.sort();
    }
    
    /// Shuffle pairs randomly
    pub fn shuffle_pairs(pairs: &mut [String]) {
        use rand::seq::SliceRandom;
        let mut rng = rand::thread_rng();
        pairs.shuffle(&mut rng);
    }
}
