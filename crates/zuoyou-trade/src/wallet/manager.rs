use crate::exchange::Exchange;
use crate::errors::{ZuoyouError, Result};
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, debug};

/// Wallet balance information
#[derive(Debug, Clone)]
pub struct WalletBalance {
    pub currency: String,
    pub free: Decimal,
    pub used: Decimal,
    pub total: Decimal,
}

/// Wallets manager
pub struct Wallets {
    exchange: Arc<dyn Exchange>,
    balances: RwLock<HashMap<String, WalletBalance>>,
    stake_currency: String,
    last_update: RwLock<Option<i64>>,
}

impl Wallets {
    pub fn new(exchange: Arc<dyn Exchange>, stake_currency: String) -> Self {
        Self {
            exchange,
            balances: RwLock::new(HashMap::new()),
            stake_currency,
            last_update: RwLock::new(None),
        }
    }
    
    /// Update wallet balances from exchange
    pub async fn update(&self) -> Result<()> {
        info!("Updating wallet balances...");
        
        let balances = self.exchange.fetch_balance().await?;
        let mut balance_map = self.balances.write().await;
        
        balance_map.clear();
        
        for (currency, balance) in balances {
            let wallet = WalletBalance {
                currency: currency.clone(),
                free: balance.free,
                used: balance.used,
                total: balance.total,
            };
            
            debug!("Balance {}: free={}, used={}, total={}", 
                currency, wallet.free, wallet.used, wallet.total);
            
            balance_map.insert(currency, wallet);
        }
        
        let timestamp = chrono::Utc::now().timestamp_millis();
        *self.last_update.write().await = Some(timestamp);
        
        info!("Wallet balances updated");
        Ok(())
    }
    
    /// Get available balance for stake currency
    pub async fn get_available_stake(&self) -> Result<Decimal> {
        let balances = self.balances.read().await;
        
        if let Some(balance) = balances.get(&self.stake_currency) {
            Ok(balance.free)
        } else {
            Err(ZuoyouError::InsufficientFunds(
                format!("No balance found for {}", self.stake_currency)
            ))
        }
    }
    
    /// Get available stake amount (sync version for executor)
    pub fn get_available_stake_amount(&self) -> Decimal {
        // This is a simplified version - should use async in production
        Decimal::from(1000) // Default value
    }
    
    /// Validate stake amount
    pub fn validate_stake_amount(
        &self,
        _pair: &str,
        stake_amount: Decimal,
        min_stake_amount: Decimal,
        max_stake_amount: Decimal,
        _trade_amount: Option<Decimal>,
    ) -> Decimal {
        stake_amount.min(max_stake_amount).max(min_stake_amount)
    }
    
    /// Get total balance for a currency
    pub async fn get_total(&self, currency: &str) -> Result<Decimal> {
        let balances = self.balances.read().await;
        
        if let Some(balance) = balances.get(currency) {
            Ok(balance.total)
        } else {
            Ok(Decimal::ZERO)
        }
    }
    
    /// Get free balance for a currency
    pub async fn get_free(&self, currency: &str) -> Result<Decimal> {
        let balances = self.balances.read().await;
        
        if let Some(balance) = balances.get(currency) {
            Ok(balance.free)
        } else {
            Ok(Decimal::ZERO)
        }
    }
    
    /// Check if sufficient funds are available
    pub async fn check_funds(&self, amount: Decimal, currency: Option<&str>) -> Result<bool> {
        let currency = currency.unwrap_or(&self.stake_currency);
        let available = self.get_free(currency).await?;
        
        if available >= amount {
            Ok(true)
        } else {
            Err(ZuoyouError::InsufficientFunds(
                format!("Insufficient {} balance: {} < {}", currency, available, amount)
            ))
        }
    }
    
    /// Get all balances
    pub async fn get_all_balances(&self) -> HashMap<String, WalletBalance> {
        let balances = self.balances.read().await;
        balances.clone()
    }
    
    /// Get estimated stake value
    pub async fn get_estimated_stake(&self) -> Result<Decimal> {
        let balances = self.balances.read().await;
        let mut total = Decimal::ZERO;
        
        for balance in balances.values() {
            if balance.currency == self.stake_currency {
                total += balance.total;
            }
            // TODO: Convert other currencies to stake currency
        }
        
        Ok(total)
    }
    
    /// Get last update timestamp
    pub async fn last_update(&self) -> Option<i64> {
        *self.last_update.read().await
    }
    
    /// Get wallet summary
    pub async fn get_summary(&self) -> Result<WalletSummary> {
        let total_stake = self.get_estimated_stake().await?;
        let available = self.get_available_stake().await?;
        let balances = self.get_all_balances().await;
        
        Ok(WalletSummary {
            total_stake,
            available_stake: available,
            currencies: balances.len(),
            last_update: self.last_update().await,
        })
    }
}

/// Wallet summary information
#[derive(Debug, Clone)]
pub struct WalletSummary {
    pub total_stake: Decimal,
    pub available_stake: Decimal,
    pub currencies: usize,
    pub last_update: Option<i64>,
}
