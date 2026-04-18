use crate::exchange::OHLCV;
use crate::strategy::IStrategy;
use crate::persistence::models::Trade;
use rust_decimal::Decimal;
use tracing::{debug, info};

/// Entry signal result
#[derive(Debug, Clone)]
pub struct EntrySignal {
    pub pair: String,
    pub enter_tag: String,
    pub enter_price: Decimal,
    pub stake_amount: Decimal,
    pub stoploss: Decimal,
}

/// Exit signal result
#[derive(Debug, Clone)]
pub struct ExitSignal {
    pub trade_id: i64,
    pub pair: String,
    pub exit_reason: String,
    pub exit_price: Decimal,
}

/// Trade analyzer
pub struct TradeAnalyzer {
    strategy: Box<dyn IStrategy>,
}

impl TradeAnalyzer {
    pub fn new(strategy: Box<dyn IStrategy>) -> Self {
        Self {
            strategy,
        }
    }
    
    /// Check for entry signal
    pub fn check_entry(
        &self,
        pair: &str,
        dataframe: &[OHLCV],
        current_price: Decimal,
        stake_amount: Decimal,
    ) -> Option<EntrySignal> {
        // Clone dataframe for indicator calculation
        let mut df = dataframe.to_vec();
        
        // Run strategy populate_indicators
        if let Err(e) = self.strategy.populate_indicators(&mut df) {
            debug!("Failed to populate indicators for {}: {}", pair, e);
            return None;
        }
        
        // Run strategy populate_entry_trend
        if let Err(e) = self.strategy.populate_entry_trend(&mut df) {
            debug!("Failed to populate entry trend for {}: {}", pair, e);
            return None;
        }
        
        // Check if last candle has entry signal
        if let Some(last_candle) = df.last()
            && last_candle.enter_signal == 1 {
                let stoploss = self.calculate_stoploss(current_price);
                let enter_tag = last_candle.enter_tag.clone().unwrap_or_else(|| "default".to_string());
                
                info!("Entry signal detected for {} at {} (tag: {})", 
                    pair, current_price, enter_tag);
                
                return Some(EntrySignal {
                    pair: pair.to_string(),
                    enter_tag,
                    enter_price: current_price,
                    stake_amount,
                    stoploss,
                });
            }
        
        None
    }
    
    /// Check for exit signal
    pub fn check_exit(
        &self,
        trade: &Trade,
        dataframe: &[OHLCV],
        current_price: Decimal,
    ) -> Option<ExitSignal> {
        // Clone dataframe for indicator calculation
        let mut df = dataframe.to_vec();
        
        // Run strategy populate_indicators
        if let Err(e) = self.strategy.populate_indicators(&mut df) {
            debug!("Failed to populate indicators for exit check: {}", e);
            return None;
        }
        
        // Run strategy populate_exit_trend
        if let Err(e) = self.strategy.populate_exit_trend(&mut df) {
            debug!("Failed to populate exit trend: {}", e);
            return None;
        }
        
        // Check if last candle has exit signal
        if let Some(last_candle) = df.last()
            && last_candle.exit_signal == 1 {
                info!("Exit signal detected for {} at {}", trade.pair, current_price);
                
                return Some(ExitSignal {
                    trade_id: trade.id,
                    pair: trade.pair.clone(),
                    exit_reason: "exit_signal".to_string(),
                    exit_price: current_price,
                });
            }
        
        // Check stoploss
        if let Some(stoploss) = trade.stop_loss
            && current_price <= stoploss {
                info!("Stoploss hit for {} at {} (stop: {})", 
                    trade.pair, current_price, stoploss);
                
                return Some(ExitSignal {
                    trade_id: trade.id,
                    pair: trade.pair.clone(),
                    exit_reason: "stop_loss".to_string(),
                    exit_price: current_price,
                });
            }
        
        // Check ROI
        if let Some(exit_signal) = self.check_roi(trade, current_price) {
            return Some(exit_signal);
        }
        
        None
    }
    
    /// Check ROI targets
    fn check_roi(&self, trade: &Trade, current_price: Decimal) -> Option<ExitSignal> {
        if trade.open_rate == Decimal::ZERO {
            return None;
        }
        
        let profit_pct = (current_price - trade.open_rate) / trade.open_rate;
        let profit_pct_f64: f64 = profit_pct.to_string().parse().unwrap_or(0.0);
        
        // Get ROI table from strategy
        let roi_table = self.strategy.minimal_roi();
        
        // Calculate trade duration in minutes
        let duration = chrono::Utc::now().signed_duration_since(trade.open_timestamp)
            .num_minutes() as u64;
        
        // Check ROI targets
        for (minutes_str, roi_pct) in &roi_table {
            if let Ok(minutes) = minutes_str.parse::<u64>()
                && duration >= minutes && profit_pct_f64 >= *roi_pct {
                    info!("ROI target reached for {} - profit: {:.2}% (target: {:.2}%)",
                        trade.pair, profit_pct_f64 * 100.0, roi_pct * 100.0);
                    
                    return Some(ExitSignal {
                        trade_id: trade.id,
                        pair: trade.pair.clone(),
                        exit_reason: format!("roi_{}", minutes),
                        exit_price: current_price,
                    });
                }
        }
        
        None
    }
    
    /// Calculate stoploss price
    fn calculate_stoploss(&self, current_price: Decimal) -> Decimal {
        let stoploss_pct = self.strategy.stoploss().abs();
        let stoploss_decimal = Decimal::from_f64_retain(stoploss_pct).unwrap_or(Decimal::from(10));
        current_price * (Decimal::ONE - stoploss_decimal / Decimal::from(100))
    }
    
    /// Calculate trailing stoploss
    pub fn calculate_trailing_stoploss(
        &self,
        trade: &Trade,
        _current_price: Decimal,
        highest_price: Decimal,
    ) -> Option<Decimal> {
        if self.strategy.trailing_stop() {
            let offset = self.strategy.trailing_stop_positive_offset();
            let offset_decimal = Decimal::from_f64_retain(offset).unwrap_or(Decimal::ZERO);
            
            let new_stoploss = highest_price * (Decimal::ONE - offset_decimal / Decimal::from(100));
            
            // Only update if new stoploss is higher than current
            if let Some(current_stoploss) = trade.stop_loss
                && new_stoploss > current_stoploss {
                    debug!("Trailing stoploss updated: {} -> {}", 
                        current_stoploss, new_stoploss);
                    return Some(new_stoploss);
                }
        }
        
        None
    }
    
    /// Get strategy info
    pub fn get_strategy_info(&self) -> (&str, &str) {
        (self.strategy.name(), self.strategy.version())
    }
}
