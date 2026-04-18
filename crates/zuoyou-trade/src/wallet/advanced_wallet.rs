/// Advanced wallet management
/// Including: positions management, cross margin support, collateral,
/// stake currency detection, real-time updates
use crate::exchange::Exchange;
use crate::errors::{ZuoyouError, Result};
use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, debug, warn};

/// Position information for futures/margin trading
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionInfo {
    pub symbol: String,
    pub side: String,  // "long" or "short"
    pub size: Decimal,
    pub entry_price: Decimal,
    pub current_price: Decimal,
    pub unrealized_pnl: Decimal,
    pub leverage: Decimal,
    pub margin: Decimal,
    pub liquidation_price: Option<Decimal>,
    pub timestamp: DateTime<Utc>,
}

/// Margin mode
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MarginMode {
    /// Isolated margin - each position has its own margin
    ISOLATED,
    /// Cross margin - shared margin across all positions
    CROSS,
}

/// Collateral information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollateralInfo {
    pub currency: String,
    pub amount: Decimal,
    pub value_in_stake: Decimal,
    pub collateral_factor: Decimal,  // e.g., 0.8 means 80% can be used as collateral
    pub effective_collateral: Decimal,
}

/// Wallet manager with advanced features
pub struct WalletManager {
    exchange: Arc<dyn Exchange>,
    balances: RwLock<HashMap<String, WalletBalance>>,
    positions: RwLock<HashMap<String, PositionInfo>>,
    collateral: RwLock<HashMap<String, CollateralInfo>>,
    stake_currency: String,
    margin_mode: MarginMode,
    last_update: RwLock<Option<DateTime<Utc>>>,
    auto_update: RwLock<bool>,
    update_interval_secs: u64,
}

impl WalletManager {
    pub fn new(
        exchange: Arc<dyn Exchange>,
        stake_currency: String,
        margin_mode: MarginMode,
        update_interval_secs: u64,
    ) -> Self {
        Self {
            exchange,
            balances: RwLock::new(HashMap::new()),
            positions: RwLock::new(HashMap::new()),
            collateral: RwLock::new(HashMap::new()),
            stake_currency,
            margin_mode,
            last_update: RwLock::new(None),
            auto_update: RwLock::new(false),
            update_interval_secs,
        }
    }
    
    // ==================== Balance Methods ====================
    
    /// Update wallet balances from exchange
    pub async fn update_balances(&self) -> Result<()> {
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
        
        *self.last_update.write().await = Some(Utc::now());
        
        info!("Wallet balances updated");
        Ok(())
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
    
    /// Get used balance for a currency
    pub async fn get_used(&self, currency: &str) -> Result<Decimal> {
        let balances = self.balances.read().await;
        
        if let Some(balance) = balances.get(currency) {
            Ok(balance.used)
        } else {
            Ok(Decimal::ZERO)
        }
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
    
    /// Get available balance for stake currency
    pub async fn get_available_stake(&self) -> Result<Decimal> {
        self.get_free(&self.stake_currency).await
    }
    
    // ==================== Position Management ====================
    
    /// Update positions from exchange
    pub async fn update_positions(&self) -> Result<()> {
        debug!("Updating positions...");
        
        // Fetch positions from exchange
        // Note: This requires exchange to support position queries
        match self.exchange.fetch_positions(None).await {
            Ok(positions) => {
                let mut pos_map = self.positions.write().await;
                pos_map.clear();
                
                for pos in positions {
                    let position_info = PositionInfo {
                        symbol: pos.symbol.clone(),
                        side: pos.side.clone(),
                        size: pos.contracts,
                        entry_price: pos.entry_price.unwrap_or(Decimal::ZERO),
                        current_price: pos.mark_price.unwrap_or(Decimal::ZERO),
                        unrealized_pnl: pos.unrealized_pnl.unwrap_or(Decimal::ZERO),
                        leverage: pos.leverage.unwrap_or(Decimal::ONE),
                        margin: Decimal::ZERO,
                        liquidation_price: pos.liquidation_price,
                        timestamp: Utc::now(),
                    };
                    
                    pos_map.insert(pos.symbol, position_info);
                }
                
                debug!("Updated {} positions", pos_map.len());
            }
            Err(e) => {
                warn!("Failed to fetch positions: {}", e);
            }
        }
        
        Ok(())
    }
    
    /// Get all positions
    pub async fn get_all_positions(&self) -> HashMap<String, PositionInfo> {
        let positions = self.positions.read().await;
        positions.clone()
    }
    
    /// Get position for a symbol
    pub async fn get_position(&self, symbol: &str) -> Option<PositionInfo> {
        let positions = self.positions.read().await;
        positions.get(symbol).cloned()
    }
    
    /// Get total position value
    pub async fn get_total_position_value(&self) -> Decimal {
        let positions = self.positions.read().await;
        positions.values()
            .map(|p| p.size * p.current_price)
            .sum()
    }
    
    /// Get total unrealized PnL
    pub async fn get_total_unrealized_pnl(&self) -> Decimal {
        let positions = self.positions.read().await;
        positions.values()
            .map(|p| p.unrealized_pnl)
            .sum()
    }
    
    // ==================== Collateral Management ====================
    
    /// Update collateral information
    pub async fn update_collateral(&self) -> Result<()> {
        debug!("Updating collateral information...");
        
        let balances = self.balances.read().await;
        let mut collateral_map = self.collateral.write().await;
        collateral_map.clear();
        
        for (currency, balance) in balances.iter() {
            // Different currencies have different collateral factors
            let collateral_factor = self.get_collateral_factor(currency);
            
            let collateral = CollateralInfo {
                currency: currency.clone(),
                amount: balance.total,
                value_in_stake: balance.total,  // TODO: Convert to stake currency
                collateral_factor,
                effective_collateral: balance.total * collateral_factor,
            };
            
            collateral_map.insert(currency.clone(), collateral);
        }
        
        debug!("Updated collateral for {} currencies", collateral_map.len());
        Ok(())
    }
    
    /// Get collateral factor for a currency
    fn get_collateral_factor(&self, currency: &str) -> Decimal {
        // Default collateral factors
        match currency {
            "USDT" | "USDC" | "BUSD" => Decimal::from_str("0.95").unwrap(),  // 95%
            "BTC" => Decimal::from_str("0.80").unwrap(),  // 80%
            "ETH" => Decimal::from_str("0.75").unwrap(),  // 75%
            _ => Decimal::from_str("0.50").unwrap(),  // 50% for others
        }
    }
    
    /// Get total collateral value
    pub async fn get_total_collateral(&self) -> Result<Decimal> {
        let collateral = self.collateral.read().await;
        let total: Decimal = collateral.values()
            .map(|c| c.effective_collateral)
            .sum();
        Ok(total)
    }
    
    /// Get collateral for a specific currency
    pub async fn get_collateral(&self, currency: &str) -> Option<CollateralInfo> {
        let collateral = self.collateral.read().await;
        collateral.get(currency).cloned()
    }
    
    // ==================== Cross Margin Support ====================
    
    /// Get available margin for cross margin mode
    pub async fn get_available_margin_cross(&self) -> Result<Decimal> {
        if self.margin_mode != MarginMode::CROSS {
            return Err(ZuoyouError::Configuration(
                "Not in cross margin mode".to_string()
            ));
        }
        
        let total_collateral = self.get_total_collateral().await?;
        let used_margin = self.get_used_margin().await?;
        
        Ok((total_collateral - used_margin).max(Decimal::ZERO))
    }
    
    /// Get used margin
    pub async fn get_used_margin(&self) -> Result<Decimal> {
        let positions = self.positions.read().await;
        let used: Decimal = positions.values()
            .map(|p| p.margin)
            .sum();
        Ok(used)
    }
    
    /// Get margin ratio (used / total)
    pub async fn get_margin_ratio(&self) -> Result<Decimal> {
        let total = self.get_total_collateral().await?;
        let used = self.get_used_margin().await?;
        
        if total == Decimal::ZERO {
            return Ok(Decimal::ZERO);
        }
        
        Ok(used / total)
    }
    
    // ==================== Stake Currency Detection ====================
    
    /// Detect stake currency from exchange
    pub async fn detect_stake_currency(&self) -> Result<String> {
        // Try to detect from balances
        let balances = self.balances.read().await;
        
        // Common stablecoins used as stake currency
        let stablecoins = vec!["USDT", "USDC", "BUSD", "DAI", "TUSD"];
        
        for stablecoin in &stablecoins {
            if let Some(balance) = balances.get(*stablecoin) {
                if balance.total > Decimal::ZERO {
                    info!("Detected stake currency: {}", stablecoin);
                    return Ok(stablecoin.to_string());
                }
            }
        }
        
        // Fallback to BTC
        if let Some(balance) = balances.get("BTC") {
            if balance.total > Decimal::ZERO {
                info!("Detected stake currency: BTC");
                return Ok("BTC".to_string());
            }
        }
        
        Err(ZuoyouError::Configuration(
            "Could not detect stake currency - no balances found".to_string()
        ))
    }
    
    /// Get stake currency
    pub fn get_stake_currency(&self) -> &str {
        &self.stake_currency
    }
    
    // ==================== Real-time Updates ====================
    
    /// Enable auto-update
    pub async fn enable_auto_update(&self) {
        *self.auto_update.write().await = true;
        info!("Auto-update enabled for wallet manager");
    }
    
    /// Disable auto-update
    pub async fn disable_auto_update(&self) {
        *self.auto_update.write().await = false;
        info!("Auto-update disabled for wallet manager");
    }
    
    /// Check if auto-update is enabled
    pub async fn is_auto_update_enabled(&self) -> bool {
        *self.auto_update.read().await
    }
    
    /// Perform full update (balances + positions + collateral)
    pub async fn full_update(&self) -> Result<()> {
        self.update_balances().await?;
        self.update_positions().await?;
        self.update_collateral().await?;
        Ok(())
    }
    
    /// Get last update time
    pub async fn get_last_update(&self) -> Option<DateTime<Utc>> {
        *self.last_update.read().await
    }
    
    /// Check if wallet needs update
    pub async fn needs_update(&self) -> bool {
        let last_update = self.get_last_update().await;
        
        match last_update {
            Some(timestamp) => {
                let elapsed = Utc::now() - timestamp;
                elapsed > Duration::seconds(self.update_interval_secs as i64)
            }
            None => true,
        }
    }
    
    // ==================== Summary and Reports ====================
    
    /// Get comprehensive wallet summary
    pub async fn get_comprehensive_summary(&self) -> Result<WalletComprehensiveSummary> {
        let total_stake = self.get_estimated_stake().await?;
        let available_stake = self.get_available_stake().await?;
        let total_position_value = self.get_total_position_value().await;
        let total_unrealized_pnl = self.get_total_unrealized_pnl().await;
        let total_collateral = self.get_total_collateral().await?;
        let used_margin = self.get_used_margin().await?;
        let margin_ratio = self.get_margin_ratio().await?;
        
        let positions = self.get_all_positions().await;
        let balances = self.get_all_balances().await;
        
        Ok(WalletComprehensiveSummary {
            total_stake,
            available_stake,
            used_stake: total_stake - available_stake,
            total_position_value,
            total_unrealized_pnl,
            total_collateral,
            used_margin,
            margin_ratio,
            position_count: positions.len(),
            currency_count: balances.len(),
            margin_mode: self.margin_mode.clone(),
            last_update: self.get_last_update().await,
        })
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
    
    /// Get all balances
    pub async fn get_all_balances(&self) -> HashMap<String, WalletBalance> {
        let balances = self.balances.read().await;
        balances.clone()
    }
}

/// Wallet balance information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletBalance {
    pub currency: String,
    pub free: Decimal,
    pub used: Decimal,
    pub total: Decimal,
}

/// Comprehensive wallet summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletComprehensiveSummary {
    pub total_stake: Decimal,
    pub available_stake: Decimal,
    pub used_stake: Decimal,
    pub total_position_value: Decimal,
    pub total_unrealized_pnl: Decimal,
    pub total_collateral: Decimal,
    pub used_margin: Decimal,
    pub margin_ratio: Decimal,
    pub position_count: usize,
    pub currency_count: usize,
    pub margin_mode: MarginMode,
    pub last_update: Option<DateTime<Utc>>,
}
