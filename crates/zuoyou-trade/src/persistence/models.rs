use serde::{Serialize, Deserialize};
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};

/// Trade model - represents a trading position
/// Mirrors freqtrade's Trade model from persistence/trade_model.py
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub id: i64,
    pub pair: String,
    pub is_open: bool,
    pub open_rate: Decimal,
    pub open_rate_requested: Option<Decimal>,
    pub close_rate: Option<Decimal>,
    pub close_rate_requested: Option<Decimal>,
    pub stake_amount: Decimal,
    pub amount: Option<Decimal>,
    pub open_timestamp: DateTime<Utc>,
    pub close_timestamp: Option<DateTime<Utc>>,
    pub open_fee: Option<Decimal>,
    pub close_fee: Option<Decimal>,
    pub close_profit: Option<Decimal>,
    pub close_profit_abs: Option<Decimal>,
    pub profit_ratio: Option<Decimal>,
    pub stop_loss: Option<Decimal>,
    pub stop_loss_pct: Option<Decimal>,
    pub initial_stop_loss: Option<Decimal>,
    pub initial_stop_loss_pct: Option<Decimal>,
    pub stop_loss_last_update: Option<DateTime<Utc>>,
    pub trailing_stop: bool,
    pub trailing_stop_positive: Option<Decimal>,
    pub trailing_stop_positive_offset: Option<Decimal>,
    pub min_rate: Option<Decimal>,
    pub max_rate: Option<Decimal>,
    pub exit_reason: Option<String>,
    pub entry_tag: Option<String>,
    pub strategy: Option<String>,
    pub timeframe: Option<String>,
    pub exchange: Option<String>,
    pub interest_rate: Option<Decimal>,
    pub liquidity: Option<Decimal>,
    pub funding_fees: Option<Decimal>,
    pub open_order_id: Option<String>,
    pub closing_order_id: Option<String>,
    pub fee_open: Option<Decimal>,
    pub fee_close: Option<Decimal>,
    pub fee_open_cost: Option<Decimal>,
    pub fee_close_cost: Option<Decimal>,
    pub fee_open_currency: Option<String>,
    pub fee_close_currency: Option<String>,

    // Position adjustment fields
    pub nr_of_successful_entries: i32,
    pub nr_of_successful_exits: i32,
    pub canceled_exit_order_count: i32,

    // Trading mode fields
    pub is_short: bool,
    pub trading_mode: Option<String>,
    pub margin_mode: Option<String>, // 'isolated' or 'cross'
    pub liquidation_price: Option<Decimal>,
    pub funding_fee: Option<DateTime<Utc>>,
    pub leverage: Decimal,

    // Stoploss on exchange fields
    pub stoploss_on_exchange: bool,
    pub stoploss_on_exchange_price: Option<Decimal>,
    pub stoploss_on_exchange_id: Option<String>,

    // Realized profit from partial exits
    pub realized_profit: Option<Decimal>,
    pub realized_stake: Option<Decimal>,

    // Additional metadata
    pub orders: Option<String>, // JSON string of orders
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Trade {
    // =========================================================================
    // Properties (mirroring freqtrade's @property decorators)
    // =========================================================================

    /// Trade direction: "long" or "short"
    pub fn trade_direction(&self) -> &str {
        if self.is_short { "short" } else { "long" }
    }

    /// Entry side: "buy" for long, "sell" for short
    pub fn entry_side(&self) -> &str {
        if self.is_short { "sell" } else { "buy" }
    }

    /// Exit side: "sell" for long, "buy" for short
    pub fn exit_side(&self) -> &str {
        if self.is_short { "buy" } else { "sell" }
    }

    /// Whether stoploss is currently trailing (initial_stop_loss differs from stop_loss)
    pub fn is_stop_loss_trailing(&self) -> bool {
        if let (Some(sl), Some(isl)) = (self.stop_loss, self.initial_stop_loss) {
            sl != isl
        } else {
            false
        }
    }

    /// Return the lower of stop_loss and liquidation_price (for longs)
    /// or the higher of stop_loss and liquidation_price (for shorts)
    pub fn stoploss_or_liquidation(&self) -> Option<Decimal> {
        match (self.stop_loss, self.liquidation_price) {
            (Some(sl), Some(liq)) => {
                if self.is_short {
                    Some(sl.max(liq))
                } else {
                    Some(sl.min(liq))
                }
            }
            (Some(sl), None) => Some(sl),
            (None, Some(liq)) => Some(liq),
            (None, None) => None,
        }
    }

    /// Whether trade has any open (non-stoploss) orders
    pub fn has_open_orders(&self, orders: &[Order]) -> bool {
        orders.iter().any(|o| o.ft_is_open && o.ft_order_side != "stoploss")
    }

    /// Whether trade has any open stoploss orders
    pub fn has_open_sl_orders(&self, orders: &[Order]) -> bool {
        orders.iter().any(|o| o.ft_is_open && o.ft_order_side == "stoploss")
    }

    /// Get all open non-stoploss orders
    pub fn open_orders<'a>(&self, orders: &'a [Order]) -> Vec<&'a Order> {
        orders.iter().filter(|o| o.ft_is_open && o.ft_order_side != "stoploss").collect()
    }

    /// Get all open stoploss orders
    pub fn open_sl_orders<'a>(&self, orders: &'a [Order]) -> Vec<&'a Order> {
        orders.iter().filter(|o| o.ft_is_open && o.ft_order_side == "stoploss").collect()
    }

    /// All orders for this trade
    pub fn all_orders<'a>(&self, orders: &'a [Order]) -> Vec<&'a Order> {
        orders.iter().filter(|o| o.ft_trade_id == self.id).collect()
    }

    /// Get date of last filled order
    pub fn date_last_filled_utc(&self, orders: &[Order]) -> Option<DateTime<Utc>> {
        self.all_orders(orders)
            .iter()
            .filter(|o| o.is_filled())
            .filter_map(|o| o.order_filled_date)
            .max()
            .or(Some(self.open_timestamp))
    }

    /// Fully canceled entry order count
    pub fn fully_canceled_entry_order_count(&self, orders: &[Order]) -> i32 {
        self.all_orders(orders)
            .iter()
            .filter(|o| o.ft_order_side == self.entry_side())
            .filter(|o| o.is_cancelled() && o.filled.unwrap_or(Decimal::ZERO) == Decimal::ZERO)
            .count() as i32
    }

    /// Count of successful entries (filled entry orders)
    pub fn nr_of_successful_entries(&self, orders: &[Order]) -> i32 {
        self.all_orders(orders)
            .iter()
            .filter(|o| o.ft_order_side == self.entry_side() && o.is_filled())
            .count() as i32
    }

    /// Count of successful exits (filled exit orders)
    pub fn nr_of_successful_exits(&self, orders: &[Order]) -> i32 {
        self.all_orders(orders)
            .iter()
            .filter(|o| o.ft_order_side == self.exit_side() && o.is_filled())
            .count() as i32
    }

    /// Get base currency from pair (e.g., "BTC" from "BTC/USDT")
    pub fn safe_base_currency(&self) -> String {
        self.pair.split('/').next().unwrap_or("").to_string()
    }

    /// Get safe open date
    pub fn safe_open_date(&self) -> DateTime<Utc> {
        self.open_timestamp
    }

    // =========================================================================
    // Order Selection (mirroring freqtrade's select_order())
    // =========================================================================

    /// Select an order matching the given criteria
    ///
    /// # Arguments
    /// * `order_side` - "buy", "sell", or "stoploss"
    /// * `is_open` - filter by open status
    /// * `only_filled` - if true, only return filled orders
    pub fn select_order<'a>(
        &self,
        orders: &'a [Order],
        order_side: &str,
        is_open: bool,
        only_filled: bool,
    ) -> Option<&'a Order> {
        self.all_orders(orders)
            .into_iter()
            .filter(|o| {
                let side_match = match order_side {
                    "stoploss" => o.ft_order_side == "stoploss",
                    "buy" | "sell" => o.ft_order_side == order_side || o.side == order_side,
                    _ => false,
                };
                let open_match = if is_open {
                    o.ft_is_open
                } else {
                    !o.ft_is_open
                };
                let filled_match = if only_filled {
                    o.is_filled()
                } else {
                    true
                };
                side_match && open_match && filled_match
            })
            .next()
    }

    // =========================================================================
    // Profit Calculation (mirroring freqtrade's calc_profit / calc_profit_ratio)
    // =========================================================================

    /// Calculate absolute profit/loss
    /// Includes fees and funding fees in the calculation
    pub fn calc_profit(&self, current_rate: Decimal) -> Decimal {
        let amount = self.amount.unwrap_or(Decimal::ZERO);
        if amount == Decimal::ZERO {
            return Decimal::ZERO;
        }

        let open_value = amount * self.open_rate;
        let close_value = amount * current_rate;

        // For short: profit = open_value - close_value
        // For long: profit = close_value - open_value
        let gross_profit = if self.is_short {
            open_value - close_value
        } else {
            close_value - open_value
        };

        // Subtract fees
        let fee_open = self.fee_open_cost.unwrap_or(Decimal::ZERO);
        let fee_close_est = if let Some(fee_rate) = self.fee_close {
            close_value * fee_rate
        } else {
            Decimal::ZERO
        };

        // Add funding fees (for futures)
        let funding = self.funding_fees.unwrap_or(Decimal::ZERO);

        gross_profit - fee_open - fee_close_est - funding
    }

    /// Calculate profit ratio (as a fraction of stake_amount)
    /// This is the percentage profit relative to the initial stake
    pub fn calc_profit_ratio(&self, current_rate: Decimal) -> Decimal {
        let profit = self.calc_profit(current_rate);
        if self.stake_amount == Decimal::ZERO {
            return Decimal::ZERO;
        }
        profit / self.stake_amount
    }

    /// Calculate close profit (when trade is closed)
    pub fn calc_close_profit(&self) -> Option<Decimal> {
        let close_rate = self.close_rate?;
        Some(self.calc_profit(close_rate))
    }

    /// Calculate close profit ratio (when trade is closed)
    pub fn calc_close_profit_ratio(&self) -> Option<Decimal> {
        let close_rate = self.close_rate?;
        Some(self.calc_profit_ratio(close_rate))
    }

    // =========================================================================
    // Stop Loss Management (mirroring freqtrade's adjust_stop_loss)
    // =========================================================================

    /// Adjust stop loss - only moves in profitable direction
    ///
    /// # Arguments
    /// * `current_rate` - current price
    /// * `stoploss_pct` - stoploss as ratio (e.g., -0.05 for 5%)
    /// * `initial` - if true, set initial stoploss
    /// * `allow_refresh` - if true, allow refreshing stoploss after order fill
    pub fn adjust_stop_loss(
        &mut self,
        current_rate: Decimal,
        stoploss_pct: f64,
        initial: bool,
    ) {
        let stoploss_abs = Decimal::try_from(stoploss_pct.abs())
            .unwrap_or(Decimal::ZERO);
        let new_stop_loss = if self.is_short {
            current_rate * (Decimal::ONE + stoploss_abs)
        } else {
            current_rate * (Decimal::ONE - stoploss_abs)
        };

        if initial {
            self.stop_loss = Some(new_stop_loss);
            self.stop_loss_pct = Some(Decimal::try_from(stoploss_pct).unwrap_or(Decimal::ZERO));
            self.initial_stop_loss = Some(new_stop_loss);
            self.initial_stop_loss_pct = Some(Decimal::try_from(stoploss_pct).unwrap_or(Decimal::ZERO));
            self.stop_loss_last_update = Some(Utc::now());
        } else {
            // Only move stoploss in profitable direction
            if let Some(current_stop) = self.stop_loss {
                let should_update = if self.is_short {
                    new_stop_loss < current_stop
                } else {
                    new_stop_loss > current_stop
                };
                if should_update {
                    self.stop_loss = Some(new_stop_loss);
                    self.stop_loss_pct = Some(Decimal::try_from(stoploss_pct).unwrap_or(Decimal::ZERO));
                    self.stop_loss_last_update = Some(Utc::now());
                }
            } else {
                self.stop_loss = Some(new_stop_loss);
                self.stop_loss_pct = Some(Decimal::try_from(stoploss_pct).unwrap_or(Decimal::ZERO));
                self.stop_loss_last_update = Some(Utc::now());
            }
        }
    }

    // =========================================================================
    // Min/Max Rate Tracking (mirroring freqtrade's adjust_min_max_rates)
    // =========================================================================

    /// Track the highest and lowest rates seen during the trade
    pub fn adjust_min_max_rates(&mut self, current_or_high: Decimal, current_or_low: Decimal) {
        // For longs: track high for ROI, low for stoploss
        // For shorts: track low for ROI, high for stoploss
        let rate_to_check = if self.is_short {
            current_or_low
        } else {
            current_or_high
        };

        if let Some(min) = self.min_rate {
            if rate_to_check < min {
                self.min_rate = Some(rate_to_check);
            }
        } else {
            self.min_rate = Some(rate_to_check);
        }

        let rate_to_check_max = if self.is_short {
            current_or_high
        } else {
            current_or_low
        };

        if let Some(max) = self.max_rate {
            if rate_to_check_max > max {
                self.max_rate = Some(rate_to_check_max);
            }
        } else {
            self.max_rate = Some(rate_to_check_max);
        }
    }

    // =========================================================================
    // Order Management
    // =========================================================================

    /// Check if fee has been updated for the given side
    pub fn fee_updated(&self, side: &str) -> bool {
        if side == self.entry_side() {
            self.fee_open.is_some()
        } else if side == self.exit_side() {
            self.fee_close.is_some()
        } else {
            false
        }
    }

    /// Recalculate trade data from all orders
    /// This is called after orders are filled to update trade state
    pub fn recalc_trade_from_orders(&mut self, orders: &[Order]) {
        let trade_orders: Vec<&Order> = self.all_orders(orders);

        // Calculate total amount from filled entry orders
        let mut total_amount = Decimal::ZERO;
        let mut total_stake = Decimal::ZERO;
        let mut total_fee = Decimal::ZERO;

        for order in trade_orders.iter().filter(|o| o.is_filled()) {
            let filled = order.filled.unwrap_or(Decimal::ZERO);
            let price = order.safe_price();
            let cost = filled * price;

            if order.ft_order_side == self.entry_side() {
                total_amount += filled;
                total_stake += cost;
            } else if order.ft_order_side == self.exit_side() {
                // Partial exit - reduce amount
                total_amount = (total_amount - filled).max(Decimal::ZERO);
                total_stake = (total_stake - cost).max(Decimal::ZERO);
            }

            if let Some(fee) = order.ft_fee_base {
                total_fee += fee;
            }
        }

        self.amount = Some(total_amount);
        self.stake_amount = total_stake;
        self.fee_open = Some(total_fee);
    }

    /// Update order fill information
    pub fn update_order_fill(
        &mut self,
        _order_id: &str,
        filled: Decimal,
        price: Decimal,
        fee: Option<Decimal>,
    ) {
        // Update trade amounts
        if let Some(ref mut amount) = self.amount {
            *amount += filled;
        } else {
            self.amount = Some(filled);
        }

        // Update open rate to average if this is an entry
        if filled > Decimal::ZERO {
            let current_total = self.open_rate * self.amount.unwrap_or(Decimal::ZERO);
            let new_total = current_total + (price * filled);
            let new_amount = self.amount.unwrap_or(Decimal::ZERO) + filled;
            if new_amount > Decimal::ZERO {
                self.open_rate = new_total / new_amount;
            }
        }

        // Update fee
        if let Some(f) = fee {
            self.fee_open_cost = Some(
                self.fee_open_cost.unwrap_or(Decimal::ZERO) + f,
            );
        }

        self.updated_at = Utc::now();
    }

    /// Update order status (for cancellations)
    pub fn update_order_status(
        &mut self,
        _order_id: &str,
        status: &str,
        filled: Decimal,
        _price: Decimal,
    ) {
        if status == "cancelled" || status == "canceled" {
            if filled == Decimal::ZERO {
                // Fully cancelled
                tracing::debug!("Order {} fully cancelled", _order_id);
            } else {
                // Partially filled before cancellation
                tracing::debug!("Order {} partially cancelled with fill: {}", _order_id, filled);
            }
        }
    }

    // =========================================================================
    // Utility Methods
    // =========================================================================

    /// Get trade duration in minutes
    pub fn get_duration_minutes(&self, current_time: DateTime<Utc>) -> i64 {
        current_time.signed_duration_since(self.open_timestamp).num_minutes()
    }

    /// Get trade duration in seconds
    pub fn get_duration_seconds(&self, current_time: DateTime<Utc>) -> i64 {
        current_time.signed_duration_since(self.open_timestamp).num_seconds()
    }

    /// Check if stoploss is reached
    pub fn is_stoploss_reached(&self, current_rate: Decimal) -> bool {
        if let Some(sl) = self.stop_loss {
            if self.is_short {
                current_rate >= sl
            } else {
                current_rate <= sl
            }
        } else {
            false
        }
    }

    /// Get open trade count (helper for in-memory trades)
    pub fn open_date_utc(&self) -> DateTime<Utc> {
        self.open_timestamp
    }
}

/// Order model - represents an exchange order
/// Mirrors freqtrade's Order model from persistence/trade_model.py
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: i64,
    pub ft_trade_id: i64,
    pub ft_order_side: String,   // 'buy', 'sell', 'stoploss'
    pub ft_pair: String,
    pub ft_is_open: bool,
    pub ft_cancel_reason: Option<String>,
    pub ft_order_tag: Option<String>,
    pub ft_fee_base: Option<Decimal>,
    pub order_type: String,      // 'limit', 'market', 'stop_loss_limit'
    pub status: Option<String>,  // 'open', 'closed', 'canceled', 'expired'
    pub order_id: String,        // Exchange order ID
    pub price: Option<Decimal>,
    pub stop_price: Option<Decimal>,
    pub average: Option<Decimal>,
    pub amount: Decimal,
    pub filled: Option<Decimal>,
    pub remaining: Option<Decimal>,
    pub cost: Option<Decimal>,
    pub order_date: Option<DateTime<Utc>>,
    pub order_filled_date: Option<DateTime<Utc>>,
    pub order_update_date: Option<DateTime<Utc>>,
    pub side: String,            // 'buy' or 'sell'
    pub symbol: Option<String>,  // Trading pair symbol
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Order {
    // =========================================================================
    // Safe Property Accessors (mirroring freqtrade's @property safe_*)
    // =========================================================================

    /// Safe amount - returns amount or falls back to ft_amount (which is `amount` field)
    pub fn safe_amount(&self) -> Decimal {
        self.amount
    }

    /// Safe price - returns average, then price, then stop_price, then ft_price (price field)
    pub fn safe_price(&self) -> Decimal {
        self.average
            .or(self.price)
            .or(self.stop_price)
            .unwrap_or(Decimal::ZERO)
    }

    /// Safe placement price - the price at which the order was placed
    pub fn safe_placement_price(&self) -> Decimal {
        self.price
            .or(self.stop_price)
            .unwrap_or(Decimal::ZERO)
    }

    /// Safe filled amount
    pub fn safe_filled(&self) -> Decimal {
        self.filled.unwrap_or(Decimal::ZERO)
    }

    /// Safe remaining amount
    pub fn safe_remaining(&self) -> Decimal {
        self.remaining
            .unwrap_or(self.safe_amount() - self.safe_filled())
    }

    /// Safe fee base
    pub fn safe_fee_base(&self) -> Decimal {
        self.ft_fee_base.unwrap_or(Decimal::ZERO)
    }

    /// Safe amount after fee
    pub fn safe_amount_after_fee(&self) -> Decimal {
        self.safe_filled() - self.safe_fee_base()
    }

    /// Stake amount for this order
    pub fn stake_amount(&self, leverage: Decimal) -> Decimal {
        if leverage > Decimal::ZERO {
            self.safe_amount() * self.safe_price() / leverage
        } else {
            self.safe_amount() * self.safe_price()
        }
    }

    /// Filled stake amount for this order
    pub fn stake_amount_filled(&self, leverage: Decimal) -> Decimal {
        if leverage > Decimal::ZERO {
            self.safe_filled() * self.safe_price() / leverage
        } else {
            self.safe_filled() * self.safe_price()
        }
    }

    // =========================================================================
    // State Checkers
    // =========================================================================

    /// Check if order is filled/closed
    pub fn is_filled(&self) -> bool {
        matches!(self.status.as_deref(), Some("closed" | "filled"))
    }

    /// Check if order is open
    pub fn is_open(&self) -> bool {
        self.ft_is_open && matches!(self.status.as_deref(), Some("open" | "new"))
    }

    /// Check if order is cancelled
    pub fn is_cancelled(&self) -> bool {
        matches!(self.status.as_deref(), Some("canceled" | "cancelled"))
    }

    /// Check if order is expired or rejected
    pub fn is_expired_or_rejected(&self) -> bool {
        matches!(self.status.as_deref(), Some("expired" | "rejected"))
    }

    /// Get filled percentage
    pub fn filled_percentage(&self) -> Decimal {
        let amount = self.safe_amount();
        if amount > Decimal::ZERO {
            (self.safe_filled() / amount) * Decimal::from(100)
        } else {
            Decimal::ZERO
        }
    }

    // =========================================================================
    // CCXT Conversion
    // =========================================================================

    /// Parse order from CCXT response object
    pub fn parse_from_ccxt_object(
        ccxt_order: &crate::exchange::types::Order,
        pair: &str,
        order_side: &str,
        amount: Decimal,
        price: Decimal,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: 0, // Will be set by database
            ft_trade_id: 0, // Will be set when associated with trade
            ft_order_side: order_side.to_string(),
            ft_pair: pair.to_string(),
            ft_is_open: true,
            ft_cancel_reason: None,
            ft_order_tag: None,
            ft_fee_base: None,
            order_type: ccxt_order.order_type.clone(),
            status: Some(ccxt_order.status.clone()),
            order_id: ccxt_order.id.clone(),
            price: Some(price),
            stop_price: None,
            average: ccxt_order.average,
            amount,
            filled: ccxt_order.filled,
            remaining: ccxt_order.remaining,
            cost: ccxt_order.cost,
            order_date: Some(now),
            order_filled_date: None,
            order_update_date: None,
            side: ccxt_order.side.clone(),
            symbol: Some(pair.to_string()),
            created_at: now,
            updated_at: now,
        }
    }

    /// Update order from CCXT response
    pub fn update_from_ccxt_object(&mut self, ccxt_order: &crate::exchange::types::Order) {
        self.status = Some(ccxt_order.status.clone());
        self.filled = ccxt_order.filled;
        self.remaining = ccxt_order.remaining;
        self.average = ccxt_order.average;
        self.cost = ccxt_order.cost;
        self.order_update_date = Some(Utc::now());

        // Update fill timestamp if order is filled
        if self.is_filled() && self.order_filled_date.is_none() {
            self.order_filled_date = Some(Utc::now());
        }

        // Close order if filled or cancelled
        if self.is_filled() || self.is_cancelled() || self.is_expired_or_rejected() {
            self.ft_is_open = false;
        }

        self.updated_at = Utc::now();
    }

    /// Convert to CCXT order format
    pub fn to_ccxt_object(&self) -> crate::exchange::types::Order {
        crate::exchange::types::Order {
            id: self.order_id.clone(),
            order_type: self.order_type.clone(),
            side: self.side.clone(),
            status: self.status.clone().unwrap_or("unknown".to_string()),
            amount: self.safe_amount(),
            filled: Some(self.safe_filled()),
            remaining: Some(self.safe_remaining()),
            price: Some(self.safe_price()),
            average: self.average,
            cost: self.cost,
            fee: None,
            timestamp: self.order_date.map(|d| d.timestamp_millis()),
            datetime: self.order_date.map(|d| d.to_rfc3339()),

            symbol: self.ft_pair.clone(),
            trades: None,
            client_order_id: None,
        }
    }
}

/// PairLock model - represents a locked trading pair
/// Mirrors freqtrade's PairLock model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairLock {
    pub id: i64,
    pub pair: String,
    pub lock_time: DateTime<Utc>,
    pub lock_end_time: DateTime<Utc>,
    pub reason: Option<String>,
    pub active: bool,
    pub side: String,  // '*', 'long', 'short'
    pub created_at: DateTime<Utc>,
}

impl PairLock {
    /// Check if lock is still active
    pub fn is_active(&self, current_time: DateTime<Utc>) -> bool {
        self.active && current_time < self.lock_end_time
    }

    /// Check if lock applies to the given side
    pub fn applies_to_side(&self, side: &str) -> bool {
        self.side == "*" || self.side == side
    }

    /// Get remaining lock duration in seconds
    pub fn remaining_seconds(&self, now: DateTime<Utc>) -> i64 {
        if self.lock_end_time > now {
            (self.lock_end_time - now).num_seconds()
        } else {
            0
        }
    }
}

/// CustomData model - for storing custom strategy data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomData {
    pub id: i64,
    pub trade_id: Option<i64>,
    pub key: String,
    pub value: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// KeyValueStore model - for storing bot-wide key-value data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyValueStore {
    pub id: i64,
    pub key: String,
    pub value: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    use std::str::FromStr;

    fn create_test_trade(is_short: bool) -> Trade {
        Trade {
            id: 1,
            pair: "BTC/USDT".to_string(),
            is_open: true,
            open_rate: dec!(50000),
            open_rate_requested: None,
            close_rate: None,
            close_rate_requested: None,
            stake_amount: dec!(1000),
            amount: Some(Decimal::from_str("0.02").unwrap_or(Decimal::ZERO)),
            open_timestamp: Utc::now() - chrono::Duration::hours(2),
            close_timestamp: None,
            open_fee: Some(Decimal::from_str("0.001").unwrap_or(Decimal::ZERO)),
            close_fee: None,
            close_profit: None,
            close_profit_abs: None,
            profit_ratio: None,
            stop_loss: Some(dec!(48000)),
            stop_loss_pct: Some(dec!(-0.04)),
            initial_stop_loss: Some(dec!(48000)),
            initial_stop_loss_pct: Some(dec!(-0.04)),
            stop_loss_last_update: None,
            trailing_stop: false,
            trailing_stop_positive: None,
            trailing_stop_positive_offset: None,
            min_rate: Some(dec!(49000)),
            max_rate: Some(dec!(51000)),
            exit_reason: None,
            entry_tag: Some("signal".to_string()),
            strategy: Some("TestStrategy".to_string()),
            timeframe: Some("5m".to_string()),
            exchange: Some("binance".to_string()),
            interest_rate: None,
            liquidity: None,
            funding_fees: None,
            open_order_id: None,
            closing_order_id: None,
            fee_open: Some(Decimal::from_str("0.001").unwrap_or(Decimal::ZERO)),
            fee_close: Some(Decimal::from_str("0.001").unwrap_or(Decimal::ZERO)),
            fee_open_cost: Some(Decimal::from_str("1").unwrap_or(Decimal::ZERO)),
            fee_close_cost: None,
            fee_open_currency: Some("USDT".to_string()),
            fee_close_currency: Some("USDT".to_string()),
            nr_of_successful_entries: 1,
            nr_of_successful_exits: 0,
            canceled_exit_order_count: 0,
            is_short,
            trading_mode: Some("spot".to_string()),
            margin_mode: None,
            liquidation_price: None,
            funding_fee: None,
            leverage: dec!(1),
            stoploss_on_exchange: false,
            stoploss_on_exchange_price: None,
            stoploss_on_exchange_id: None,
            realized_profit: None,
            realized_stake: None,
            orders: None,
            created_at: Utc::now() - chrono::Duration::hours(2),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_trade_direction() {
        let long_trade = create_test_trade(false);
        assert_eq!(long_trade.trade_direction(), "long");

        let short_trade = create_test_trade(true);
        assert_eq!(short_trade.trade_direction(), "short");
    }

    #[test]
    fn test_entry_exit_side() {
        let long_trade = create_test_trade(false);
        assert_eq!(long_trade.entry_side(), "buy");
        assert_eq!(long_trade.exit_side(), "sell");

        let short_trade = create_test_trade(true);
        assert_eq!(short_trade.entry_side(), "sell");
        assert_eq!(short_trade.exit_side(), "buy");
    }

    #[test]
    fn test_calc_profit_long() {
        let trade = create_test_trade(false);
        // Long trade: profit = (current - open) * amount
        let profit = trade.calc_profit(dec!(52000));
        assert!(profit > Decimal::ZERO, "Long trade should be profitable at 52000");
    }

    #[test]
    fn test_calc_profit_short() {
        let trade = create_test_trade(true);
        // Short trade: profit = (open - current) * amount
        let profit = trade.calc_profit(dec!(48000));
        assert!(profit > Decimal::ZERO, "Short trade should be profitable at 48000");
    }

    #[test]
    fn test_stoploss_reached_long() {
        let mut trade = create_test_trade(false);
        trade.stop_loss = Some(dec!(48000));

        assert!(trade.is_stoploss_reached(dec!(47000)), "Stoploss should be hit below 48000");
        assert!(!trade.is_stoploss_reached(dec!(49000)), "Stoploss should not be hit above 48000");
    }

    #[test]
    fn test_stoploss_reached_short() {
        let mut trade = create_test_trade(true);
        trade.stop_loss = Some(dec!(52000));

        assert!(trade.is_stoploss_reached(dec!(53000)), "Short stoploss should be hit above 52000");
        assert!(!trade.is_stoploss_reached(dec!(51000)), "Short stoploss should not be hit below 52000");
    }

    #[test]
    fn test_adjust_stop_loss_long() {
        let mut trade = create_test_trade(false);
        let initial_sl = trade.stop_loss.unwrap();

        // Move stoploss up (more profitable for long)
        trade.adjust_stop_loss(dec!(55000), 0.05, false);
        let new_sl = trade.stop_loss.unwrap();
        assert!(new_sl > initial_sl, "Stoploss should move up for long");
    }

    #[test]
    fn test_adjust_stop_loss_short() {
        let mut trade = create_test_trade(true);
        trade.stop_loss = Some(dec!(52000));
        let initial_sl = trade.stop_loss.unwrap();

        // Move stoploss down (more profitable for short)
        trade.adjust_stop_loss(dec!(48000), 0.05, false);
        let new_sl = trade.stop_loss.unwrap();
        assert!(new_sl < initial_sl, "Stoploss should move down for short");
    }

    #[test]
    fn test_adjust_min_max_rates() {
        let mut trade = create_test_trade(false);
        // Initial: min_rate=49000, max_rate=51000
        // For longs: rate_to_check=current_or_high=53000, rate_to_check_max=current_or_low=47000
        // 53000 > 49000 so min_rate unchanged; 47000 < 51000 so max_rate unchanged
        trade.adjust_min_max_rates(dec!(53000), dec!(47000));

        assert_eq!(trade.min_rate.unwrap(), dec!(49000));
        assert_eq!(trade.max_rate.unwrap(), dec!(51000));
    }

    #[test]
    fn test_stoploss_or_liquidation_long() {
        let mut trade = create_test_trade(false);
        trade.stop_loss = Some(dec!(48000));
        trade.liquidation_price = Some(dec!(45000));

        // For long: should return min(stop_loss, liquidation)
        assert_eq!(trade.stoploss_or_liquidation(), Some(dec!(45000)));
    }

    #[test]
    fn test_stoploss_or_liquidation_short() {
        let mut trade = create_test_trade(true);
        trade.stop_loss = Some(dec!(52000));
        trade.liquidation_price = Some(dec!(55000));

        // For short: should return max(stop_loss, liquidation)
        assert_eq!(trade.stoploss_or_liquidation(), Some(dec!(55000)));
    }

    #[test]
    fn test_is_stop_loss_trailing() {
        let mut trade = create_test_trade(false);

        // Initial: stop_loss == initial_stop_loss, so not trailing
        assert!(!trade.is_stop_loss_trailing());

        // Move stoploss
        trade.adjust_stop_loss(dec!(55000), 0.03, false);

        // Now stop_loss != initial_stop_loss, so trailing
        assert!(trade.is_stop_loss_trailing());
    }

    #[test]
    fn test_order_safe_properties() {
        let order = Order {
            id: 1,
            ft_trade_id: 1,
            ft_order_side: "buy".to_string(),
            ft_pair: "BTC/USDT".to_string(),
            ft_is_open: true,
            ft_cancel_reason: None,
            ft_order_tag: None,
            ft_fee_base: Some(dec!(0)),
            order_type: "limit".to_string(),
            status: Some("open".to_string()),
            order_id: "test-123".to_string(),
            price: Some(dec!(50000)),
            stop_price: None,
            average: None,
            amount: dec!(0),
            filled: Some(dec!(0)),
            remaining: None,
            cost: Some(dec!(1000)),
            order_date: Some(Utc::now()),
            order_filled_date: None,
            order_update_date: None,
            side: "buy".to_string(),
            symbol: Some("BTC/USDT".to_string()),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        assert_eq!(order.safe_amount(), dec!(0));
        assert_eq!(order.safe_price(), dec!(50000));
        assert_eq!(order.safe_filled(), dec!(0));
        assert!(order.is_open());
        assert!(!order.is_filled());
    }
}
