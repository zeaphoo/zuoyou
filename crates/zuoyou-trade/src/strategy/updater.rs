/// Strategy Updater
/// 
/// Updates outdated strategy files to the current version format

use crate::errors::{Result, ZuoyouError};
use std::path::{Path, PathBuf};
use std::fs;
use tracing::{info, warn};

/// Strategy updater
pub struct StrategyUpdater;

impl StrategyUpdater {
    /// Update a strategy file
    pub fn update_strategy(path: &Path) -> Result<()> {
        info!("Updating strategy: {}", path.display());
        
        if !path.exists() {
            return Err(ZuoyouError::Configuration(
                format!("Strategy file not found: {}", path.display())
            ));
        }
        
        let content = fs::read_to_string(path)?;
        
        // Check version and apply updates
        let updated_content = Self::apply_updates(&content)?;
        
        // Backup original
        let backup_path = path.with_extension("rs.bak");
        fs::copy(path, &backup_path)?;
        info!("Backup created: {}", backup_path.display());
        
        // Write updated content
        fs::write(path, updated_content)?;
        info!("Strategy updated successfully");
        
        Ok(())
    }
    
    /// Apply updates to strategy content
    fn apply_updates(content: &str) -> Result<String> {
        let mut updated = content.to_string();
        
        // Update deprecated method names
        updated = Self::update_method_names(&updated);
        
        // Update deprecated imports
        updated = Self::update_imports(&updated);
        
        // Update deprecated attributes
        updated = Self::update_attributes(&updated);
        
        Ok(updated)
    }
    
    /// Update deprecated method names
    fn update_method_names(content: &str) -> String {
        let replacements = vec![
            ("populate_buy_trend", "populate_entry_trend"),
            ("populate_sell_trend", "populate_exit_trend"),
            ("check_buy_signal", "check_entry_signal"),
            ("check_sell_signal", "check_exit_signal"),
            ("custom_buy", "custom_entry"),
            ("custom_sell", "custom_exit"),
        ];
        
        let mut updated = content.to_string();
        for (old, new) in replacements {
            updated = updated.replace(old, new);
        }
        updated
    }
    
    /// Update deprecated imports
    fn update_imports(content: &str) -> String {
        // Add any import updates here
        content.to_string()
    }
    
    /// Update deprecated attributes
    fn update_attributes(content: &str) -> String {
        // Add any attribute updates here
        content.to_string()
    }
    
    /// Check if strategy needs update
    pub fn needs_update(path: &Path) -> Result<bool> {
        if !path.exists() {
            return Ok(false);
        }
        
        let content = fs::read_to_string(path)?;
        
        // Check for deprecated patterns
        let deprecated_patterns = vec![
            "populate_buy_trend",
            "populate_sell_trend",
            "check_buy_signal",
            "check_sell_signal",
            "custom_buy",
            "custom_sell",
        ];
        
        for pattern in deprecated_patterns {
            if content.contains(pattern) {
                return Ok(true);
            }
        }
        
        Ok(false)
    }
    
    /// Update multiple strategies
    pub fn update_strategies(strategy_paths: &[PathBuf]) -> Result<UpdateSummary> {
        let mut summary = UpdateSummary::default();
        
        for path in strategy_paths {
            match Self::update_strategy(path) {
                Ok(_) => summary.updated += 1,
                Err(e) => {
                    summary.failed += 1;
                    summary.errors.push(format!("{}: {}", path.display(), e));
                }
            }
        }
        
        Ok(summary)
    }
    
    /// Scan directory for strategies needing update
    pub fn scan_for_updates(dir: &Path) -> Result<Vec<PathBuf>> {
        let mut needs_update = vec![];
        
        if !dir.exists() {
            return Ok(needs_update);
        }
        
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_file() && path.extension().map_or(false, |e| e == "rs") {
                if Self::needs_update(&path)? {
                    needs_update.push(path);
                }
            }
        }
        
        Ok(needs_update)
    }
}

/// Update summary
#[derive(Debug, Default)]
pub struct UpdateSummary {
    pub updated: usize,
    pub failed: usize,
    pub errors: Vec<String>,
}

impl UpdateSummary {
    /// Print summary
    pub fn print(&self) {
        info!("Strategy Update Summary:");
        info!("  Updated: {}", self.updated);
        info!("  Failed: {}", self.failed);
        
        if !self.errors.is_empty() {
            warn!("Errors:");
            for error in &self.errors {
                warn!("  - {}", error);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_update_method_names() {
        let input = "fn populate_buy_trend(&self)";
        let output = StrategyUpdater::update_method_names(input);
        assert!(output.contains("populate_entry_trend"));
        assert!(!output.contains("populate_buy_trend"));
    }

}
