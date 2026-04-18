/// Advanced leverage and margin features
/// Including: leverage calculation, liquidation price, interest calculation,
/// margin modes, collateral management, position sizing, funding rates, leverage tiers
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{info, debug};

use crate::errors::{Result, ZuoyouError};

// ==================== Advanced Leverage Calculation ====================

/// Leverage calculator with full precision
pub struct AdvancedLeverageCalculator;

impl AdvancedLeverageCalculator {
    /// Calculate effective leverage
    pub fn calculate_effective_leverage(
        _position_size: f64,
        margin: f64,
        borrowed_amount: f64,
    ) -> f64 {
        if margin == 0.0 {
            return 1.0;
        }
        (margin + borrowed_amount) / margin
    }
    
    /// Calculate required margin for target leverage
    pub fn calculate_required_margin(
        position_size: f64,
        target_leverage: f64,
    ) -> f64 {
        if target_leverage <= 0.0 {
            return position_size;
        }
        position_size / target_leverage
    }
    
    /// Calculate maximum position size
    pub fn calculate_max_position_size(
        available_margin: f64,
        leverage: f64,
    ) -> f64 {
        available_margin * leverage
    }
    
    /// Calculate leveraged ROI
    pub fn calculate_leveraged_roi(
        entry_price: f64,
        exit_price: f64,
        leverage: f64,
        is_long: bool,
        fees: f64,
    ) -> f64 {
        let price_change_pct = if is_long {
            (exit_price - entry_price) / entry_price
        } else {
            (entry_price - exit_price) / entry_price
        };
        
        let gross_roi = price_change_pct * leverage;
        let net_roi = gross_roi - fees;
        
        net_roi * 100.0
    }
    
    /// Calculate break-even price
    pub fn calculate_break_even_price(
        entry_price: f64,
        leverage: f64,
        fees_pct: f64,
        is_long: bool,
    ) -> f64 {
        let fee_impact = fees_pct / leverage;
        
        if is_long {
            entry_price * (1.0 + fee_impact)
        } else {
            entry_price * (1.0 - fee_impact)
        }
    }
}

// ==================== Precise Liquidation Price ====================

/// Precise liquidation price calculator
pub struct PreciseLiquidationCalculator;

impl PreciseLiquidationCalculator {
    /// Calculate liquidation price for long position (precise)
    pub fn calculate_long_liquidation_precise(
        entry_price: f64,
        leverage: f64,
        maintenance_margin_rate: f64,
        taker_fee_rate: f64,
    ) -> f64 {
        let initial_margin = 1.0 / leverage;
        let total_fees = taker_fee_rate * 2.0; // Open + close
        
        let liquidation_price = entry_price * (1.0 - initial_margin + maintenance_margin_rate + total_fees);
        
        liquidation_price.max(0.0)
    }
    
    /// Calculate liquidation price for short position (precise)
    pub fn calculate_short_liquidation_precise(
        entry_price: f64,
        leverage: f64,
        maintenance_margin_rate: f64,
        taker_fee_rate: f64,
    ) -> f64 {
        let initial_margin = 1.0 / leverage;
        let total_fees = taker_fee_rate * 2.0;
        
        let liquidation_price = entry_price * (1.0 + initial_margin - maintenance_margin_rate - total_fees);
        
        liquidation_price
    }
    
    /// Calculate distance to liquidation
    pub fn calculate_liquidation_distance(
        current_price: f64,
        liquidation_price: f64,
        is_long: bool,
    ) -> f64 {
        if current_price == 0.0 {
            return 0.0;
        }
        
        let distance = if is_long {
            (current_price - liquidation_price) / current_price
        } else {
            (liquidation_price - current_price) / current_price
        };
        
        distance * 100.0
    }
    
    /// Calculate margin call price
    pub fn calculate_margin_call_price(
        entry_price: f64,
        leverage: f64,
        margin_call_threshold: f64,
        is_long: bool,
    ) -> f64 {
        let initial_margin = 1.0 / leverage;
        let price_change = initial_margin * margin_call_threshold;
        
        if is_long {
            entry_price * (1.0 - price_change)
        } else {
            entry_price * (1.0 + price_change)
        }
    }
}

// ==================== Advanced Interest Calculation ====================

/// Advanced interest calculator for margin trading
pub struct AdvancedInterestCalculator {
    pub interest_rates: HashMap<String, InterestRateInfo>,
}

/// Interest rate information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterestRateInfo {
    pub currency: String,
    pub hourly_rate: f64,
    pub daily_rate: f64,
    pub annual_rate: f64,
    pub last_updated: DateTime<Utc>,
}

impl AdvancedInterestCalculator {
    pub fn new() -> Self {
        Self {
            interest_rates: HashMap::new(),
        }
    }
    
    /// Calculate compound interest
    pub fn calculate_compound_interest(
        &self,
        principal: f64,
        currency: &str,
        hours: f64,
    ) -> f64 {
        let rate_info = self.interest_rates.get(currency);
        let hourly_rate = rate_info.map(|r| r.hourly_rate).unwrap_or(0.0001);
        
        // Compound interest formula: P * (1 + r)^t
        principal * (1.0 + hourly_rate).powf(hours) - principal
    }
    
    /// Calculate simple interest
    pub fn calculate_simple_interest(
        &self,
        principal: f64,
        currency: &str,
        hours: f64,
    ) -> f64 {
        let rate_info = self.interest_rates.get(currency);
        let hourly_rate = rate_info.map(|r| r.hourly_rate).unwrap_or(0.0001);
        
        principal * hourly_rate * hours
    }
    
    /// Update interest rate from exchange
    pub fn update_interest_rate(
        &mut self,
        currency: &str,
        hourly_rate: f64,
    ) {
        let daily_rate = hourly_rate * 24.0;
        let annual_rate = daily_rate * 365.0;
        
        self.interest_rates.insert(currency.to_string(), InterestRateInfo {
            currency: currency.to_string(),
            hourly_rate,
            daily_rate,
            annual_rate,
            last_updated: Utc::now(),
        });
        
        debug!(
            "Updated interest rate for {}: {:.6}%/hour ({:.4}%/day, {:.2}%/year)",
            currency,
            hourly_rate * 100.0,
            daily_rate * 100.0,
            annual_rate * 100.0
        );
    }
    
    /// Calculate total interest for multiple positions
    pub fn calculate_total_interest(
        &self,
        positions: &[PositionBorrowInfo],
    ) -> f64 {
        positions.iter()
            .map(|pos| {
                self.calculate_simple_interest(
                    pos.borrowed_amount,
                    &pos.currency,
                    pos.hours_borrowed,
                )
            })
            .sum()
    }
}

/// Position borrow information
#[derive(Debug, Clone)]
pub struct PositionBorrowInfo {
    pub currency: String,
    pub borrowed_amount: f64,
    pub hours_borrowed: f64,
}

// ==================== Margin Mode Management ====================

/// Margin mode manager
pub struct MarginModeManager {
    pub default_mode: MarginModeType,
    pub pair_modes: HashMap<String, MarginModeType>,
}

/// Margin mode type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MarginModeType {
    ISOLATED,
    CROSS,
}

impl MarginModeManager {
    pub fn new(default_mode: MarginModeType) -> Self {
        Self {
            default_mode,
            pair_modes: HashMap::new(),
        }
    }
    
    /// Get margin mode for pair
    pub fn get_margin_mode(&self, pair: &str) -> MarginModeType {
        self.pair_modes.get(pair)
            .cloned()
            .unwrap_or(self.default_mode.clone())
    }
    
    /// Set margin mode for pair
    pub fn set_margin_mode(&mut self, pair: &str, mode: MarginModeType) {
        let mode_log = format!("{:?}", mode);
        self.pair_modes.insert(pair.to_string(), mode);
        info!("Set margin mode for {} to {}", pair, mode_log);
    }
    
    /// Calculate margin requirement based on mode
    pub fn calculate_margin_requirement(
        &self,
        pair: &str,
        position_size: f64,
        leverage: f64,
    ) -> f64 {
        let base_margin = position_size / leverage;
        
        match self.get_margin_mode(pair) {
            MarginModeType::ISOLATED => {
                // Isolated: only allocated margin
                base_margin
            }
            MarginModeType::CROSS => {
                // Cross: can use entire balance
                base_margin
            }
        }
    }
    
    /// Calculate liquidation price based on margin mode
    pub fn calculate_liquidation_by_mode(
        &self,
        pair: &str,
        entry_price: f64,
        leverage: f64,
        total_balance: f64,
        position_size: f64,
        is_long: bool,
    ) -> f64 {
        match self.get_margin_mode(pair) {
            MarginModeType::ISOLATED => {
                // Isolated: based on position margin only
                if is_long {
                    entry_price * (1.0 - 1.0 / leverage)
                } else {
                    entry_price * (1.0 + 1.0 / leverage)
                }
            }
            MarginModeType::CROSS => {
                // Cross: based on total balance
                let effective_leverage = position_size / total_balance;
                if is_long {
                    entry_price * (1.0 - 1.0 / effective_leverage)
                } else {
                    entry_price * (1.0 + 1.0 / effective_leverage)
                }
            }
        }
    }
}

// ==================== Collateral Management ====================

/// Collateral manager
pub struct CollateralManager {
    pub collaterals: HashMap<String, CollateralInfo>,
    pub total_collateral_value: f64,
}

/// Collateral information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollateralInfo {
    pub currency: String,
    pub amount: f64,
    pub price_usd: f64,
    pub collateral_factor: f64,
    pub value_usd: f64,
    pub effective_collateral: f64,
    pub locked: f64,
    pub available: f64,
}

impl CollateralManager {
    pub fn new() -> Self {
        Self {
            collaterals: HashMap::new(),
            total_collateral_value: 0.0,
        }
    }
    
    /// Add or update collateral
    pub fn update_collateral(
        &mut self,
        currency: &str,
        amount: f64,
        price_usd: f64,
        collateral_factor: f64,
    ) {
        let value_usd = amount * price_usd;
        let effective_collateral = value_usd * collateral_factor;
        
        let locked = self.collaterals.get(currency)
            .map(|c| c.locked)
            .unwrap_or(0.0);
        
        let available = amount - locked;
        
        self.collaterals.insert(currency.to_string(), CollateralInfo {
            currency: currency.to_string(),
            amount,
            price_usd,
            collateral_factor,
            value_usd,
            effective_collateral,
            locked,
            available: available.max(0.0),
        });
        
        self.recalculate_total();
    }
    
    /// Lock collateral for position
    pub fn lock_collateral(&mut self, currency: &str, amount: f64) -> Result<()> {
        if let Some(collateral) = self.collaterals.get_mut(currency) {
            if collateral.available < amount {
                return Err(ZuoyouError::InsufficientFunds(
                    format!("Insufficient collateral: available={}, required={}", 
                        collateral.available, amount)
                ));
            }
            
            collateral.locked += amount;
            collateral.available -= amount;
            
            Ok(())
        } else {
            Err(ZuoyouError::Configuration(
                format!("Collateral currency {} not found", currency)
            ))
        }
    }
    
    /// Unlock collateral
    pub fn unlock_collateral(&mut self, currency: &str, amount: f64) {
        if let Some(collateral) = self.collaterals.get_mut(currency) {
            let unlock_amount = amount.min(collateral.locked);
            collateral.locked -= unlock_amount;
            collateral.available += unlock_amount;
        }
    }
    
    /// Get total effective collateral
    pub fn get_total_effective_collateral(&self) -> f64 {
        self.collaterals.values()
            .map(|c| c.effective_collateral)
            .sum()
    }
    
    /// Recalculate total collateral value
    fn recalculate_total(&mut self) {
        self.total_collateral_value = self.collaterals.values()
            .map(|c| c.value_usd)
            .sum();
    }
    
    /// Get collateral utilization
    pub fn get_collateral_utilization(&self) -> f64 {
        if self.total_collateral_value == 0.0 {
            return 0.0;
        }
        
        let total_locked: f64 = self.collaterals.values()
            .map(|c| c.locked * c.price_usd)
            .sum();
        
        total_locked / self.total_collateral_value * 100.0
    }
}

// ==================== Position Sizing with Leverage ====================

/// Position size calculator with leverage
pub struct LeveragedPositionSizer;

impl LeveragedPositionSizer {
    /// Calculate position size with leverage
    pub fn calculate_position_size(
        account_balance: f64,
        risk_per_trade_pct: f64,
        entry_price: f64,
        stop_loss_price: f64,
        leverage: f64,
    ) -> f64 {
        let risk_amount = account_balance * (risk_per_trade_pct / 100.0);
        let price_risk = (entry_price - stop_loss_price).abs();
        
        if price_risk == 0.0 {
            return 0.0;
        }
        
        // Position size without leverage
        let position_size_no_leverage = risk_amount / (price_risk / entry_price);
        
        // With leverage
        position_size_no_leverage * leverage
    }
    
    /// Calculate optimal leverage
    pub fn calculate_optimal_leverage(
        win_rate: f64,
        avg_win: f64,
        avg_loss: f64,
        max_drawdown_tolerance: f64,
    ) -> f64 {
        // Kelly Criterion modified for leverage
        let kelly_pct = (win_rate * avg_win - (1.0 - win_rate) * avg_loss) / avg_loss;
        
        // Conservative leverage (half Kelly)
        let conservative_leverage = kelly_pct / 2.0;
        
        // Cap at max drawdown tolerance
        conservative_leverage.min(max_drawdown_tolerance)
    }
    
    /// Calculate risk-adjusted position size
    pub fn calculate_risk_adjusted_size(
        account_balance: f64,
        max_risk_pct: f64,
        volatility: f64,
        leverage: f64,
    ) -> f64 {
        let base_size = account_balance * (max_risk_pct / 100.0);
        
        // Adjust for volatility (higher volatility = smaller position)
        let volatility_adjustment = 1.0 / volatility.max(0.01);
        
        base_size * leverage * volatility_adjustment
    }
}

// ==================== Funding Rate Handling ====================

/// Funding rate manager
pub struct FundingRateManager {
    pub funding_rates: HashMap<String, FundingRateInfo>,
    pub funding_history: HashMap<String, Vec<FundingRateRecord>>,
}

/// Funding rate information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundingRateInfo {
    pub pair: String,
    pub current_rate: f64,
    pub predicted_rate: f64,
    pub next_funding_time: DateTime<Utc>,
    pub last_updated: DateTime<Utc>,
}

/// Funding rate record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundingRateRecord {
    pub timestamp: DateTime<Utc>,
    pub rate: f64,
    pub mark_price: f64,
}

impl FundingRateManager {
    pub fn new() -> Self {
        Self {
            funding_rates: HashMap::new(),
            funding_history: HashMap::new(),
        }
    }
    
    /// Update funding rate
    pub fn update_funding_rate(
        &mut self,
        pair: &str,
        current_rate: f64,
        predicted_rate: f64,
        next_funding_time: DateTime<Utc>,
    ) {
        self.funding_rates.insert(pair.to_string(), FundingRateInfo {
            pair: pair.to_string(),
            current_rate,
            predicted_rate,
            next_funding_time,
            last_updated: Utc::now(),
        });
        
        // Add to history
        self.funding_history.entry(pair.to_string()).or_insert_with(Vec::new)
            .push(FundingRateRecord {
                timestamp: Utc::now(),
                rate: current_rate,
                mark_price: 0.0, // Would be provided
            });
    }
    
    /// Calculate expected funding cost
    pub fn calculate_expected_funding_cost(
        &self,
        pair: &str,
        position_size: f64,
        hours_to_hold: f64,
    ) -> f64 {
        let rate_info = self.funding_rates.get(pair);
        let rate = rate_info.map(|r| r.predicted_rate).unwrap_or(0.0001);
        
        // Funding typically every 8 hours
        let funding_periods = hours_to_hold / 8.0;
        
        position_size * rate * funding_periods
    }
    
    /// Get average funding rate
    pub fn get_average_funding_rate(&self, pair: &str, periods: usize) -> f64 {
        if let Some(history) = self.funding_history.get(pair) {
            if history.is_empty() {
                return 0.0;
            }
            
            let recent: Vec<&FundingRateRecord> = history.iter()
                .rev()
                .take(periods)
                .collect();
            
            if recent.is_empty() {
                return 0.0;
            }
            
            let sum: f64 = recent.iter().map(|r| r.rate).sum();
            sum / recent.len() as f64
        } else {
            0.0
        }
    }
    
    /// Check if funding rate is favorable
    pub fn is_funding_favorable(&self, pair: &str, is_long: bool) -> bool {
        if let Some(rate_info) = self.funding_rates.get(pair) {
            if is_long {
                // Long pays funding when rate is positive
                rate_info.current_rate < 0.0
            } else {
                // Short pays funding when rate is negative
                rate_info.current_rate > 0.0
            }
        } else {
            false
        }
    }
}

// ==================== Leverage Tiers ====================

/// Leverage tiers manager
pub struct LeverageTiersManager {
    pub tiers: HashMap<String, Vec<LeverageTier>>,
}

/// Leverage tier
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeverageTier {
    pub tier: usize,
    pub max_leverage: f64,
    pub min_notional: f64,
    pub max_notional: f64,
    pub maintenance_margin_rate: f64,
    pub initial_margin_rate: f64,
}

impl LeverageTiersManager {
    pub fn new() -> Self {
        Self {
            tiers: HashMap::new(),
        }
    }
    
    /// Add leverage tiers for a pair
    pub fn add_tiers(&mut self, pair: &str, tiers: Vec<LeverageTier>) {
        self.tiers.insert(pair.to_string(), tiers);
    }
    
    /// Get maximum leverage for position size
    pub fn get_max_leverage_for_size(&self, pair: &str, notional_value: f64) -> f64 {
        if let Some(tiers) = self.tiers.get(pair) {
            for tier in tiers {
                if notional_value >= tier.min_notional && notional_value <= tier.max_notional {
                    return tier.max_leverage;
                }
            }
            // If exceeds all tiers, return lowest leverage
            tiers.last().map(|t| t.max_leverage).unwrap_or(1.0)
        } else {
            1.0
        }
    }
    
    /// Get maintenance margin rate for position size
    pub fn get_maintenance_margin_rate(&self, pair: &str, notional_value: f64) -> f64 {
        if let Some(tiers) = self.tiers.get(pair) {
            for tier in tiers {
                if notional_value >= tier.min_notional && notional_value <= tier.max_notional {
                    return tier.maintenance_margin_rate;
                }
            }
            tiers.last().map(|t| t.maintenance_margin_rate).unwrap_or(0.01)
        } else {
            0.01
        }
    }
    
    /// Get initial margin rate for position size
    pub fn get_initial_margin_rate(&self, pair: &str, notional_value: f64) -> f64 {
        if let Some(tiers) = self.tiers.get(pair) {
            for tier in tiers {
                if notional_value >= tier.min_notional && notional_value <= tier.max_notional {
                    return tier.initial_margin_rate;
                }
            }
            tiers.last().map(|t| t.initial_margin_rate).unwrap_or(1.0)
        } else {
            1.0
        }
    }
    
    /// Calculate position risk level
    pub fn calculate_risk_level(&self, pair: &str, notional_value: f64) -> RiskLevel {
        if let Some(tiers) = self.tiers.get(pair) {
            for (i, tier) in tiers.iter().enumerate() {
                if notional_value >= tier.min_notional && notional_value <= tier.max_notional {
                    let tier_pct = i as f64 / tiers.len() as f64;
                    
                    if tier_pct < 0.33 {
                        return RiskLevel::LOW;
                    } else if tier_pct < 0.66 {
                        return RiskLevel::MEDIUM;
                    } else {
                        return RiskLevel::HIGH;
                    }
                }
            }
        }
        
        RiskLevel::LOW
    }
}

/// Risk level
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RiskLevel {
    LOW,
    MEDIUM,
    HIGH,
    CRITICAL,
}
