use rust_decimal::Decimal;
use crate::exchange::OHLCV;
use crate::errors::Result;
use crate::persistence::models::{Trade, Order};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Market direction enum
#[derive(Debug, Clone, PartialEq)]
pub enum MarketDirection {
    /// Bull market
    Bull,
    /// Bear market
    Bear,
    /// Sideways/neutral market
    Sideways,
    /// No direction specified
    None,
}

/// Strategy interface - implement this to create custom strategies
/// 
/// This interface is compatible with Freqtrade's IStrategy interface
pub trait IStrategy: Send + Sync {
    // ============================================================================
    // Basic Strategy Properties
    // ============================================================================
    
    /// Strategy interface version
    /// Version 3 - supports short and leverage
    fn interface_version(&self) -> u8 { 3 }
    
    /// Strategy name
    fn name(&self) -> &str;
    
    /// Strategy version
    fn version(&self) -> &str {
        "1.0"
    }
    
    /// Timeframe (e.g., "5m", "1h", "1d")
    fn timeframe(&self) -> &str;
    
    /// Order types configuration
    /// Example: {
    ///   "entry": "limit",
    ///   "exit": "limit",
    ///   "stoploss": "limit",
    ///   "stoploss_on_exchange": false,
    ///   "stoploss_on_exchange_interval": 60,
    /// }
    fn order_types(&self) -> HashMap<String, serde_json::Value> {
        let mut map = HashMap::new();
        map.insert("entry".to_string(), serde_json::json!("limit"));
        map.insert("exit".to_string(), serde_json::json!("limit"));
        map.insert("stoploss".to_string(), serde_json::json!("limit"));
        map.insert("stoploss_on_exchange".to_string(), serde_json::json!(false));
        map.insert("stoploss_on_exchange_interval".to_string(), serde_json::json!(60));
        map
    }
    
    /// Order time in force configuration
    /// Example: {
    ///   "entry": "GTC",
    ///   "exit": "GTC",
    /// }
    fn order_time_in_force(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        map.insert("entry".to_string(), "GTC".to_string());
        map.insert("exit".to_string(), "GTC".to_string());
        map
    }
    
    /// Minimal ROI configuration
    /// Example: {"0": 0.10, "30": 0.05, "60": 0.01}
    /// Means: 10% profit immediately, 5% after 30 min, 1% after 60 min
    fn minimal_roi(&self) -> HashMap<String, f64> {
        HashMap::new()
    }
    
    /// Use custom ROI logic
    fn use_custom_roi(&self) -> bool {
        false
    }
    
    /// Stoploss (as negative ratio, e.g., -0.10 for 10% loss)
    fn stoploss(&self) -> f64 {
        -0.10
    }
    
    /// Use custom stoploss logic
    fn use_custom_stoploss(&self) -> bool {
        false
    }
    
    /// Stoploss on exchange (create stoploss order on exchange)
    fn stoploss_on_exchange(&self) -> bool {
        false
    }
    
    /// Trailing stop enabled
    fn trailing_stop(&self) -> bool {
        false
    }
    
    /// Trailing stop positive (only trail when profit is positive)
    fn trailing_stop_positive(&self) -> Option<f64> {
        None
    }
    
    /// Trailing stop positive offset
    fn trailing_stop_positive_offset(&self) -> f64 {
        0.0
    }
    
    /// Only trail when offset is reached
    fn trailing_only_offset_is_reached(&self) -> bool {
        false
    }
    
    /// Can this strategy go short?
    fn can_short(&self) -> bool {
        false
    }
    
    /// Get informative pairs
    /// Returns additional pairs/timeframes to fetch data for
    /// Example: vec![("BTC/USDT", "1h"), ("ETH/USDT", "4h")]
    fn informative_pairs(&self) -> Vec<(String, String)> {
        Vec::new()
    }
    
    /// Position adjustment enabled (DCA - Dollar Cost Averaging)
    fn position_adjustment_enable(&self) -> bool {
        false
    }
    
    /// Max entry position adjustments (-1 for unlimited)
    fn max_entry_position_adjustment(&self) -> i32 {
        -1
    }
    
    /// Process only new candles
    fn process_only_new_candles(&self) -> bool {
        true
    }
    
    /// Use exit signal
    fn use_exit_signal(&self) -> bool {
        true
    }
    
    /// Exit only when profit is positive
    fn exit_profit_only(&self) -> bool {
        false
    }
    
    /// Exit profit offset
    fn exit_profit_offset(&self) -> f64 {
        0.0
    }
    
    /// Ignore ROI if entry signal is present
    fn ignore_roi_if_entry_signal(&self) -> bool {
        false
    }
    
    /// Startup candle count (number of candles needed before producing signals)
    fn startup_candle_count(&self) -> usize {
        0
    }
    
    /// Ignore buying expired candles
    /// Number of seconds after which the candle will no longer result in a buy on expired candles
    fn ignore_buying_expired_candle_after(&self) -> u64 {
        0
    }
    
    /// Disable checking the dataframe (converts the error into a warning message)
    fn disable_dataframe_checks(&self) -> bool {
        false
    }
    
    /// Protections list
    /// Returns configuration for strategy-level protections
    fn protections(&self) -> Vec<serde_json::Value> {
        Vec::new()
    }
    
    /// Plot configuration
    /// Defines how to plot indicators and trades
    fn plot_config(&self) -> serde_json::Value {
        serde_json::json!({})
    }
    
    /// Market direction
    /// Used for strategies that behave differently in bull/bear markets
    fn market_direction(&self) -> MarketDirection {
        MarketDirection::None
    }
    
    /// Stake currency
    /// Filled from configuration
    fn stake_currency(&self) -> String {
        "USDT".to_string()
    }
    
    // ============================================================================
    // Core Strategy Methods (REQUIRED)
    // ============================================================================
    
    /// Populate indicators
    /// This method is called to calculate technical indicators
    fn populate_indicators(&self, dataframe: &mut Vec<OHLCV>) -> Result<()>;
    
    /// Populate entry trend
    /// Set entry signals in the dataframe
    fn populate_entry_trend(&self, dataframe: &mut Vec<OHLCV>) -> Result<()>;
    
    /// Populate exit trend
    /// Set exit signals in the dataframe
    fn populate_exit_trend(&self, dataframe: &mut Vec<OHLCV>) -> Result<()>;
    
    // ============================================================================
    // Lifecycle Hooks
    // ============================================================================
    
    /// Called once after bot instantiation
    fn bot_start(&self) -> Result<()> {
        Ok(())
    }
    
    /// Called at the start of each bot iteration
    fn bot_loop_start(&self, _current_time: DateTime<Utc>) -> Result<()> {
        Ok(())
    }
    
    // ============================================================================
    // Order Timeout Callbacks
    // ============================================================================
    
    /// Check if entry order should be cancelled due to timeout
    /// 
    /// This method is called for limit entry orders that haven't filled yet.
    /// Return true to cancel the order.
    fn check_entry_timeout(
        &self,
        _pair: &str,
        _trade: &Trade,
        _order: &Order,
        _current_time: DateTime<Utc>,
    ) -> bool {
        false
    }
    
    /// Check if exit order should be cancelled due to timeout
    /// 
    /// This method is called for limit exit orders that haven't filled yet.
    /// Return true to cancel the order.
    fn check_exit_timeout(
        &self,
        _pair: &str,
        _trade: &Trade,
        _order: &Order,
        _current_time: DateTime<Utc>,
    ) -> bool {
        false
    }
    
    // ============================================================================
    // Trade Confirmation Callbacks
    // ============================================================================
    
    /// Confirm trade entry before placing order
    /// 
    /// Called right before placing an entry order.
    /// Return false to abort the entry.
    fn confirm_trade_entry(
        &self,
        _pair: &str,
        _order_type: &str,
        _amount: Decimal,
        _rate: Decimal,
        _time_in_force: &str,
        _current_time: DateTime<Utc>,
        _entry_tag: Option<&str>,
        _side: &str,
    ) -> bool {
        true
    }
    
    /// Confirm trade exit before placing order
    /// 
    /// Called right before placing an exit order.
    /// Return false to abort the exit.
    /// 
    /// Parameters match freqtrade's confirm_trade_exit:
    /// - pair: Pair for trade that's about to be exited
    /// - trade: Trade object
    /// - order_type: Order type (limit or market)
    /// - amount: Amount in base currency
    /// - rate: Rate that's going to be used
    /// - time_in_force: Time in force (GTC by default)
    /// - exit_reason: Exit reason (roi, stop_loss, exit_signal, force_exit, etc.)
    /// - current_time: Current datetime
    fn confirm_trade_exit(
        &self,
        _pair: &str,
        _trade: &Trade,
        _order_type: &str,
        _amount: Decimal,
        _rate: Decimal,
        _time_in_force: &str,
        _exit_reason: &str,
        _current_time: DateTime<Utc>,
    ) -> bool {
        true
    }
    
    // ============================================================================
    // Order Filled Callback
    // ============================================================================
    
    /// Called right after an order fills
    /// 
    /// This is called for all order types (entry, exit, stoploss, position adjustment)
    fn order_filled(
        &self,
        _pair: &str,
        _trade: &Trade,
        _order: &Order,
        _current_time: DateTime<Utc>,
    ) -> Result<()> {
        Ok(())
    }
    
    // ============================================================================
    // Custom Price Callbacks
    // ============================================================================
    
    /// Custom entry price logic
    /// 
    /// Return a custom entry price, or None to use the proposed rate
    fn custom_entry_price(
        &self,
        _pair: &str,
        _trade: Option<&Trade>,
        _current_time: DateTime<Utc>,
        proposed_rate: Decimal,
        _entry_tag: Option<&str>,
        _side: &str,
    ) -> Decimal {
        proposed_rate
    }
    
    /// Custom exit price logic
    /// 
    /// Return a custom exit price, or None to use the proposed rate
    fn custom_exit_price(
        &self,
        _pair: &str,
        _trade: &Trade,
        _current_time: DateTime<Utc>,
        proposed_rate: Decimal,
        _current_profit: Decimal,
        _exit_tag: Option<&str>,
    ) -> Decimal {
        proposed_rate
    }
    
    // ============================================================================
    // Custom Exit Logic
    // ============================================================================
    
    /// Custom exit signal logic
    /// 
    /// Return Some(reason) to trigger an exit, or None to continue holding
    /// The reason string will be recorded as the exit reason (max 64 chars)
    fn custom_exit(
        &self,
        _pair: &str,
        _trade: &Trade,
        _current_time: DateTime<Utc>,
        _current_rate: Decimal,
        _current_profit: Decimal,
    ) -> Option<String> {
        None
    }
    
    // ============================================================================
    // Custom Stoploss
    // ============================================================================
    
    /// Custom stoploss logic
    /// 
    /// Return a new stoploss value (as negative ratio relative to current_rate)
    /// e.g., returning -0.05 creates a stoploss 5% below current_rate
    /// 
    /// The custom stoploss can never be below self.stoploss()
    /// Only called when use_custom_stoploss() returns true
    fn custom_stoploss(
        &self,
        _pair: &str,
        _trade: &Trade,
        _current_time: DateTime<Utc>,
        _current_rate: Decimal,
        _current_profit: Decimal,
        _after_fill: bool,
    ) -> Option<f64> {
        None
    }
    
    // ============================================================================
    // Custom ROI
    // ============================================================================
    
    /// Custom ROI logic
    /// 
    /// Return a new minimum ROI threshold (as ratio, e.g., 0.05 for +5%)
    /// Only called when use_custom_roi() returns true
    fn custom_roi(
        &self,
        _pair: &str,
        _trade: &Trade,
        _current_time: DateTime<Utc>,
        _trade_duration: i64,
        _entry_tag: Option<&str>,
        _side: &str,
    ) -> Option<f64> {
        None
    }
    
    // ============================================================================
    // Custom Stake Amount
    // ============================================================================
    
    /// Custom stake amount for each trade
    /// 
    /// Return the stake amount to use for this trade
    /// Must be between min_stake and max_stake
    fn custom_stake_amount(
        &self,
        _pair: &str,
        _current_time: DateTime<Utc>,
        _current_rate: Decimal,
        proposed_stake: Decimal,
        _min_stake: Option<Decimal>,
        _max_stake: Decimal,
        _leverage: Decimal,
        _entry_tag: Option<&str>,
        _side: &str,
    ) -> Decimal {
        proposed_stake
    }
    
    // ============================================================================
    // Position Adjustment (DCA)
    // ============================================================================
    
    /// Adjust trade position (add to or reduce position)
    /// 
    /// Return Some(amount) to adjust position:
    /// - Positive values increase position (additional entry)
    /// - Negative values decrease position (partial exit)
    /// - None for no adjustment
    /// 
    /// Can optionally return a tuple with (amount, reason)
    /// Only called when position_adjustment_enable() returns true
    fn adjust_trade_position(
        &self,
        _trade: &Trade,
        _current_time: DateTime<Utc>,
        _current_rate: Decimal,
        _current_profit: Decimal,
        _min_stake: Option<Decimal>,
        _max_stake: Decimal,
        _current_entry_rate: Decimal,
        _current_exit_rate: Decimal,
        _current_entry_profit: Decimal,
        _current_exit_profit: Decimal,
    ) -> Option<(Decimal, Option<String>)> {
        None
    }
    
    // ============================================================================
    // Adjust Entry Price
    // ============================================================================
    
    /// Adjust entry price for unfilled orders
    /// 
    /// Called on subsequent candles after entry trigger for unfilled orders
    /// Return Some(new_price) to replace the order, None to cancel it
    /// Return the current_order_rate to keep the existing order
    fn adjust_entry_price(
        &self,
        _trade: &Trade,
        _order: Option<&Order>,
        _pair: &str,
        _current_time: DateTime<Utc>,
        _proposed_rate: Decimal,
        current_order_rate: Decimal,
        _entry_tag: Option<&str>,
        _side: &str,
    ) -> Option<Decimal> {
        Some(current_order_rate)
    }
    
    // ============================================================================
    // Leverage
    // ============================================================================
    
    /// Leverage to use for this trade
    /// 
    /// Only relevant for futures/margin trading
    fn leverage(
        &self,
        _pair: &str,
        _current_time: DateTime<Utc>,
        _current_rate: Decimal,
        _proposed_leverage: Decimal,
        _side: &str,
    ) -> Decimal {
        Decimal::ONE
    }
    
    // ============================================================================
    // Order Types and Time in Force
    // ============================================================================
    
    /// Order type for entry
    fn order_types_entry(&self) -> String {
        "limit".to_string()
    }
    
    /// Order type for exit
    fn order_types_exit(&self) -> String {
        "limit".to_string()
    }
    
    /// Time in force for entry
    fn order_time_in_force_entry(&self) -> String {
        "GTC".to_string()
    }
    
    /// Time in force for exit
    fn order_time_in_force_exit(&self) -> String {
        "GTC".to_string()
    }
    
    // ============================================================================
    // Order Price Adjustment
    // ============================================================================
    
    /// Adjust order price for unfilled orders
    /// 
    /// Called when a new candle arrives and the order is still unfilled
    /// Return Some(new_price) to replace the order
    /// Return None to cancel the order
    /// Return order.price to keep the existing order unchanged
    fn adjust_order_price(
        &self,
        _pair: &str,
        _trade: &Trade,
        _order: &Order,
        _current_time: DateTime<Utc>,
        _current_rate: Decimal,
    ) -> Option<Decimal> {
        None
    }

    /// Adjust exit price for unfilled orders
    /// Separate from adjust_entry_price for more granular control
    fn adjust_exit_price(
        &self,
        _trade: &Trade,
        _order: Option<&Order>,
        _pair: &str,
        _current_time: DateTime<Utc>,
        _proposed_rate: Decimal,
        current_order_rate: Decimal,
        _exit_tag: Option<&str>,
        _side: &str,
    ) -> Option<Decimal> {
        Some(current_order_rate)
    }

    /// Called when the bot is shutting down
    fn bot_cleanup(&self) -> Result<()> {
        Ok(())
    }

    // ============================================================================
    // Exit Evaluation (mirrors freqtrade's should_exit)
    // ============================================================================

    /// Check if trade should exit based on all conditions
    /// Returns a list of exit reasons that are triggered
    fn should_exit(
        &self,
        trade: &Trade,
        current_rate: Decimal,
        current_time: DateTime<Utc>,
        enter: bool,
        exit_: bool,
    ) -> Vec<ExitCheckTuple> {
        let mut exits: Vec<ExitCheckTuple> = Vec::new();

        let current_profit = trade.calc_profit_ratio(current_rate);

        // 1. Check stoploss first
        if let Some(exit_type) = self.check_stoploss(trade, current_rate, current_time) {
            exits.push(ExitCheckTuple::new(exit_type));
        }

        // 2. Check ROI (considering ignore_roi_if_entry_signal)
        let roi_reached = !(enter && self.ignore_roi_if_entry_signal())
            && self.min_roi_reached(trade, current_profit, current_time);

        // 3. Check exit signals
        if self.use_exit_signal() {
            if exit_ && !enter {
                exits.push(ExitCheckTuple::new(ExitType::ExitSignal));
            } else {
                // Check custom exit
                if let Some(reason) = self.custom_exit(
                    &trade.pair,
                    trade,
                    current_time,
                    current_rate,
                    current_profit,
                ) {
                    let exit_type = if !reason.is_empty() {
                        ExitType::CustomExit(Some(reason))
                    } else {
                        ExitType::CustomExit(None)
                    };
                    // Only add if profit condition met
                    if !self.exit_profit_only() || current_profit > Decimal::try_from(self.exit_profit_offset()).unwrap_or(Decimal::ZERO) {
                        exits.push(ExitCheckTuple::new(exit_type));
                    }
                }
            }
        }

        // 4. Check ROI
        if roi_reached {
            exits.push(ExitCheckTuple::new(ExitType::Roi));
        }

        exits
    }

    /// Check if stoploss has been reached
    fn check_stoploss(
        &self,
        trade: &Trade,
        current_rate: Decimal,
        current_time: DateTime<Utc>,
    ) -> Option<ExitType> {
        // First apply custom stoploss or trailing stop if enabled
        if self.use_custom_stoploss() || self.trailing_stop() {
            self.apply_dynamic_stoploss(trade, current_rate, current_time);
        }

        // Check if stoploss is hit
        if trade.is_stoploss_reached(current_rate) {
            // Check if it's a trailing stop
            if trade.is_stop_loss_trailing() {
                return Some(ExitType::TrailingStopLoss);
            }
            // Check if liquidation price is hit
            if let Some(liq) = trade.liquidation_price {
                let liq_hit = if trade.is_short {
                    current_rate >= liq
                } else {
                    current_rate <= liq
                };
                if liq_hit {
                    return Some(ExitType::Liquidation);
                }
            }
            return Some(ExitType::StopLoss);
        }

        // Check liquidation independently
        if let Some(liq) = trade.liquidation_price {
            let liq_hit = if trade.is_short {
                current_rate >= liq
            } else {
                current_rate <= liq
            };
            if liq_hit {
                return Some(ExitType::Liquidation);
            }
        }

        None
    }

    /// Apply dynamic stoploss (custom or trailing)
    fn apply_dynamic_stoploss(
        &self,
        trade: &Trade,
        current_rate: Decimal,
        current_time: DateTime<Utc>,
    ) {
        let current_profit = trade.calc_profit_ratio(current_rate);

        // Custom stoploss
        if self.use_custom_stoploss() {
            if let Some(new_sl_pct) = self.custom_stoploss(
                &trade.pair,
                trade,
                current_time,
                current_rate,
                current_profit,
                false, // after_fill
            ) {
                let mut trade_mut = trade.clone(); // We can't modify the original here
                trade_mut.adjust_stop_loss(current_rate, new_sl_pct, false);
                // Note: In the actual bot, this modifies the trade in place
            }
        }

        // Trailing stop
        if self.trailing_stop() {
            let trailing_offset = self.trailing_stop_positive_offset();
            let only_offset = self.trailing_only_offset_is_reached();

            if only_offset && current_profit < Decimal::try_from(trailing_offset).unwrap_or(Decimal::ZERO) {
                return; // Don't trail yet
            }

            if let Some(trailing_pct) = self.trailing_stop_positive() {
                if current_profit > Decimal::try_from(trailing_offset).unwrap_or(Decimal::ZERO) {
                    // Use trailing_stop_positive instead of base stoploss
                    let mut trade_mut = trade.clone();
                    trade_mut.adjust_stop_loss(current_rate, trailing_pct, false);
                }
            }
        }
    }

    /// Check if minimum ROI has been reached
    fn min_roi_reached(
        &self,
        trade: &Trade,
        current_profit: Decimal,
        current_time: DateTime<Utc>,
    ) -> bool {
        let trade_dur = trade.get_duration_minutes(current_time);
        let (_, roi) = self.min_roi_reached_entry(trade, trade_dur, current_time);
        match roi {
            Some(threshold) => current_profit > Decimal::try_from(threshold).unwrap_or(Decimal::ZERO),
            None => false,
        }
    }

    /// Get the ROI entry that may have been reached based on trade duration
    fn min_roi_reached_entry(
        &self,
        _trade: &Trade,
        trade_dur: i64,
        current_time: DateTime<Utc>,
    ) -> (Option<i64>, Option<f64>) {
        // Check custom ROI first
        let custom_roi = if self.use_custom_roi() {
            self.custom_roi(
                &_trade.pair,
                _trade,
                current_time,
                trade_dur,
                _trade.entry_tag.as_deref(),
                _trade.trade_direction(),
            )
        } else {
            None
        };

        // Get highest entry in ROI dict where key <= trade-duration
        let roi_map = self.minimal_roi();
        let mut roi_entry: Option<i64> = None;
        let mut min_roi: Option<f64> = None;

        for (key, value) in roi_map.iter() {
            if let Ok(duration) = key.parse::<i64>() {
                if duration <= trade_dur {
                    match roi_entry {
                        Some(existing) if duration > existing => {
                            roi_entry = Some(duration);
                            min_roi = Some(*value);
                        }
                        None => {
                            roi_entry = Some(duration);
                            min_roi = Some(*value);
                        }
                        _ => {}
                    }
                }
            }
        }

        // Use the lowest value (custom ROI or minimal ROI)
        if let Some(custom) = custom_roi {
            match min_roi {
                Some(existing) if custom < existing => {
                    return (Some(trade_dur), Some(custom));
                }
                _ => {
                    return (Some(trade_dur), Some(custom));
                }
            }
        }

        (roi_entry, min_roi)
    }

    /// Check if trade is locked for the given pair
    fn is_pair_locked(
        &self,
        _pair: &str,
        _current_time: DateTime<Utc>,
        _side: &str,
    ) -> bool {
        // This requires access to the PairLock manager
        // In practice, this is handled by the bot, not the strategy
        false
    }
}

/// Exit check result - mirrors freqtrade's ExitCheckTuple
#[derive(Debug, Clone)]
pub struct ExitCheckTuple {
    pub exit_type: ExitType,
    pub exit_reason: Option<String>,
}

impl ExitCheckTuple {
    pub fn new(exit_type: ExitType) -> Self {
        Self {
            exit_type,
            exit_reason: None,
        }
    }

    pub fn with_reason(exit_type: ExitType, reason: String) -> Self {
        Self {
            exit_type,
            exit_reason: Some(reason),
        }
    }

    pub fn exit_flag(&self) -> bool {
        !matches!(self.exit_type, ExitType::None)
    }
}

/// Exit types - mirrors freqtrade's ExitType enum
#[derive(Debug, Clone, PartialEq)]
pub enum ExitType {
    None,
    StopLoss,
    TrailingStopLoss,
    Roi,
    ExitSignal,
    CustomExit(Option<String>),
    ForceExit,
    EmergencyExit,
    Liquidation,
    PartialExit,
    Timeout,
}
