use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::debug;

/// Leverage management
pub struct LeverageManager {
    leverage_cache: HashMap<String, LeverageConfig>,
}

impl LeverageManager {
    pub fn new() -> Self {
        Self {
            leverage_cache: HashMap::new(),
        }
    }
    
    /// Get maximum leverage for a pair
    pub fn get_max_leverage(&self, pair: &str) -> f64 {
        if let Some(config) = self.leverage_cache.get(pair) {
            config.max_leverage
        } else {
            1.0 // Default to no leverage
        }
    }
    
    /// Set leverage for a pair
    pub fn set_leverage(&mut self, pair: &str, leverage: f64) -> std::result::Result<(), String> {
        debug!("Setting leverage for {} to {}", pair, leverage);
        
        let config = self.leverage_cache.entry(pair.to_string())
            .or_insert(LeverageConfig {
                max_leverage: 1.0,
                current_leverage: 1.0,
            });
        
        config.current_leverage = leverage.min(config.max_leverage);
        
        Ok(())
    }
    
    /// Update leverage tiers from exchange
    pub fn update_leverage_tiers(&mut self, pair: &str, max_leverage: f64) {
        let config = self.leverage_cache.entry(pair.to_string())
            .or_insert(LeverageConfig {
                max_leverage: 1.0,
                current_leverage: 1.0,
            });
        
        config.max_leverage = max_leverage;
        
        debug!("Updated leverage tiers for {}: max={}", pair, max_leverage);
    }
}

#[derive(Debug, Clone)]
struct LeverageConfig {
    max_leverage: f64,
    current_leverage: f64,
}

/// Interest calculation for leverage trading
pub struct InterestCalculator {
    hourly_interest_rates: HashMap<String, f64>,
}

impl InterestCalculator {
    pub fn new() -> Self {
        Self {
            hourly_interest_rates: HashMap::new(),
        }
    }
    
    /// Calculate interest for a position
    pub fn calculate_interest(
        &self,
        borrowed_amount: f64,
        currency: &str,
        hours: f64,
    ) -> f64 {
        let hourly_rate = self.hourly_interest_rates.get(currency)
            .copied()
            .unwrap_or(0.0001); // Default 0.01% per hour
        
        borrowed_amount * hourly_rate * hours
    }
    
    /// Update interest rates
    pub fn update_interest_rate(&mut self, currency: &str, hourly_rate: f64) {
        self.hourly_interest_rates.insert(currency.to_string(), hourly_rate);
    }
}

/// Liquidation price calculation
pub struct LiquidationCalculator;

impl LiquidationCalculator {
    /// Calculate liquidation price for long position
    pub fn calculate_long_liquidation(
        entry_price: f64,
        leverage: f64,
        maintenance_margin_ratio: f64,
    ) -> f64 {
        let liquidation_price = entry_price * (1.0 - 1.0 / leverage + maintenance_margin_ratio);
        liquidation_price.max(0.0)
    }
    
    /// Calculate liquidation price for short position
    pub fn calculate_short_liquidation(
        entry_price: f64,
        leverage: f64,
        maintenance_margin_ratio: f64,
    ) -> f64 {
        let liquidation_price = entry_price * (1.0 + 1.0 / leverage - maintenance_margin_ratio);
        liquidation_price
    }
    
    /// Calculate leverage from liquidation price
    pub fn calculate_leverage_from_liquidation(
        entry_price: f64,
        liquidation_price: f64,
        is_long: bool,
    ) -> f64 {
        if is_long {
            if entry_price <= liquidation_price {
                return 1.0;
            }
            1.0 / (1.0 - liquidation_price / entry_price)
        } else {
            if liquidation_price <= entry_price {
                return 1.0;
            }
            1.0 / (liquidation_price / entry_price - 1.0)
        }
    }
}

/// Funding fees for futures trading
pub struct FundingFeeCalculator;

impl FundingFeeCalculator {
    /// Calculate funding fee
    pub fn calculate_funding_fee(
        position_size: f64,
        funding_rate: f64,
        hours: f64,
    ) -> f64 {
        position_size * funding_rate * hours / 8.0 // Funding typically every 8 hours
    }
    
    /// Get funding rate from exchange
    pub async fn get_funding_rate(exchange: &str, pair: &str) -> std::result::Result<f64, String> {
        // TODO: Fetch from exchange API
        debug!("Fetching funding rate for {}/{}", exchange, pair);
        Ok(0.0001) // Placeholder
    }
}

/// Margin mode
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum MarginMode {
    Isolated,
    Cross,
}

/// Trading mode
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TradingModeExtended {
    Spot,
    Margin,
    Futures,
}

/// Position information
#[derive(Debug, Clone, Serialize)]
pub struct PositionInfo {
    pub pair: String,
    pub side: String, // long or short
    pub amount: f64,
    pub entry_price: f64,
    pub current_price: f64,
    pub leverage: f64,
    pub margin: f64,
    pub liquidation_price: f64,
    pub unrealized_pnl: f64,
    pub funding_fees: f64,
    pub margin_mode: MarginMode,
}

impl PositionInfo {
    /// Calculate unrealized PnL
    pub fn calculate_pnl(&self) -> f64 {
        let price_diff = if self.side == "long" {
            self.current_price - self.entry_price
        } else {
            self.entry_price - self.current_price
        };
        
        price_diff * self.amount * self.leverage
    }
    
    /// Calculate ROI
    pub fn calculate_roi(&self) -> f64 {
        if self.margin == 0.0 {
            return 0.0;
        }
        self.calculate_pnl() / self.margin
    }
    
    /// Check if position is close to liquidation
    pub fn is_near_liquidation(&self, threshold: f64) -> bool {
        let distance = if self.side == "long" {
            (self.current_price - self.liquidation_price) / self.current_price
        } else {
            (self.liquidation_price - self.current_price) / self.current_price
        };
        
        distance < threshold
    }
}
