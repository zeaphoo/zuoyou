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
    dry_run_wallet: Decimal,
    dry_run: bool,
}

impl Wallets {
    pub fn new(exchange: Arc<dyn Exchange>, stake_currency: String) -> Self {
        Self {
            exchange,
            balances: RwLock::new(HashMap::new()),
            stake_currency,
            last_update: RwLock::new(None),
            dry_run_wallet: Decimal::ZERO,
            dry_run: false,
        }
    }

    /// Create wallets with dry-run support
    pub fn new_with_dry_run(
        exchange: Arc<dyn Exchange>,
        stake_currency: String,
        dry_run_wallet: Decimal,
        dry_run: bool,
    ) -> Self {
        Self {
            exchange,
            balances: RwLock::new(HashMap::new()),
            stake_currency,
            last_update: RwLock::new(None),
            dry_run_wallet,
            dry_run,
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
        if self.dry_run {
            return self.dry_run_wallet;
        }
        // This is a simplified version - should use async in production
        Decimal::from(1000) // Default value
    }

    /// Check if exit amount is available (for partial exits)
    /// Mirrors Freqtrade's wallets.check_exit_amount()
    pub async fn check_exit_amount(
        &self,
        trade: &crate::persistence::models::Trade,
        amount: Decimal,
    ) -> Result<Decimal> {
        let trade_amount = trade.amount.unwrap_or(Decimal::ZERO);

        if amount > trade_amount {
            debug!(
                "Amount {} > trade amount {} - adjusting to trade amount",
                amount, trade_amount
            );
            return Ok(trade_amount);
        }

        // In futures mode, we might have position constraints
        // For now, just validate the amount is positive and within trade bounds
        if amount <= Decimal::ZERO {
            return Err(ZuoyouError::InsufficientFunds(
                "Exit amount must be positive".to_string(),
            ));
        }

        if amount > trade_amount {
            return Err(ZuoyouError::InsufficientFunds(format!(
                "Exit amount {} exceeds trade amount {}",
                amount, trade_amount
            )));
        }

        Ok(amount)
    }

    /// Get the trade stake amount considering available funds
    /// Mirrors Freqtrade's wallets.get_trade_stake_amount()
    pub async fn get_trade_stake_amount(
        &self,
        stake_amount: Decimal,
        _max_open_trades: i32,
        force_allow: bool,
    ) -> Result<Option<Decimal>> {
        if stake_amount <= Decimal::ZERO {
            return Ok(None);
        }

        // In dry run mode, check against dry_run_wallet
        if self.dry_run {
            let available = self.dry_run_wallet;
            if available < stake_amount && !force_allow {
                debug!(
                    "Stake amount {} exceeds dry_run_wallet {}",
                    stake_amount, available
                );
                return Ok(None);
            }
            return Ok(Some(stake_amount));
        }

        // In live mode, check actual balance
        let total_balance = self.get_estimated_stake().await?;

        // Calculate total stake in open trades
        let total_stake_open = self.get_total_stake_in_trades().await;

        // Available for new trades
        let available = total_balance - total_stake_open;

        if available < stake_amount && !force_allow {
            debug!(
                "Stake amount {} exceeds available funds {} (total: {}, used: {})",
                stake_amount, available, total_balance, total_stake_open
            );
            return Ok(None);
        }

        Ok(Some(stake_amount.min(available)))
    }

    /// Get total stake currently used in open trades
    async fn get_total_stake_in_trades(&self) -> Decimal {
        // This would sum up all open trade stake amounts
        // For now, return 0 - the bot core tracks this separately
        Decimal::ZERO
    }

    /// Update free balance after an order (dry-run only)
    pub async fn update_free_balance(&self, currency: &str, amount: Decimal, subtract: bool) {
        if !self.dry_run {
            return;
        }

        let mut balances = self.balances.write().await;
        if let Some(balance) = balances.get_mut(currency) {
            if subtract {
                balance.free = (balance.free - amount).max(Decimal::ZERO);
                balance.used += amount;
            } else {
                balance.used = (balance.used - amount).max(Decimal::ZERO);
                balance.free += amount;
            }
        } else {
            balances.insert(
                currency.to_string(),
                WalletBalance {
                    currency: currency.to_string(),
                    free: if subtract {
                        (self.dry_run_wallet - amount).max(Decimal::ZERO)
                    } else {
                        self.dry_run_wallet + amount
                    },
                    used: Decimal::ZERO,
                    total: self.dry_run_wallet,
                },
            );
        }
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
            // Other currencies counted but not converted (would need price feed)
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
