use serde::{Serialize, Deserialize};
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};

/// Trade model - represents a trading position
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
    
    // Trading mode fields
    pub is_short: bool,
    pub trading_mode: Option<String>,
    pub liquidation_price: Option<Decimal>,
    pub funding_fee: Option<DateTime<Utc>>,
    pub leverage: Decimal,
    
    // Stoploss on exchange fields
    pub stoploss_on_exchange: bool,
    pub stoploss_on_exchange_price: Option<Decimal>,
    pub stoploss_on_exchange_id: Option<String>,
    
    // Additional metadata
    pub orders: Option<String>, // JSON string of orders
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Trade {
    /// Calculate current profit
    pub fn calc_profit(&self, current_rate: Decimal) -> Decimal {
        if self.is_short {
            (self.open_rate - current_rate) / self.open_rate
        } else {
            (current_rate - self.open_rate) / self.open_rate
        }
    }
    
    /// Calculate current profit ratio
    pub fn calc_profit_ratio(&self, current_rate: Decimal) -> Decimal {
        let profit = self.calc_profit(current_rate);
        profit * self.leverage
    }
    
    /// Get trade duration in minutes
    pub fn get_duration_minutes(&self, current_time: DateTime<Utc>) -> i64 {
        current_time.signed_duration_since(self.open_timestamp).num_minutes()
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
    
    /// Adjust stop loss
    pub fn adjust_stop_loss(&mut self, current_rate: Decimal, stoploss_pct: f64, initial: bool) {
        let stoploss_decimal = Decimal::try_from(stoploss_pct.abs()).unwrap_or(Decimal::ZERO);
        let new_stop_loss = if self.is_short {
            current_rate * (Decimal::ONE + stoploss_decimal)
        } else {
            current_rate * (Decimal::ONE - stoploss_decimal)
        };
        
        if initial {
            self.stop_loss = Some(new_stop_loss);
            self.stop_loss_pct = Some(Decimal::try_from(stoploss_pct).unwrap_or(Decimal::ZERO));
            self.initial_stop_loss = Some(new_stop_loss);
            self.initial_stop_loss_pct = Some(Decimal::try_from(stoploss_pct).unwrap_or(Decimal::ZERO));
        } else {
            // Only move stoploss in profitable direction
            if let Some(current_stop) = self.stop_loss {
                if self.is_short && new_stop_loss < current_stop {
                    self.stop_loss = Some(new_stop_loss);
                    self.stop_loss_pct = Some(Decimal::try_from(stoploss_pct).unwrap_or(Decimal::ZERO));
                } else if !self.is_short && new_stop_loss > current_stop {
                    self.stop_loss = Some(new_stop_loss);
                    self.stop_loss_pct = Some(Decimal::try_from(stoploss_pct).unwrap_or(Decimal::ZERO));
                }
            } else {
                self.stop_loss = Some(new_stop_loss);
                self.stop_loss_pct = Some(Decimal::try_from(stoploss_pct).unwrap_or(Decimal::ZERO));
            }
        }
    }
    
    /// Get date of last filled order
    pub fn date_last_filled_utc(&self) -> Option<DateTime<Utc>> {
        // TODO: Parse from orders JSON
        None
    }
    
    /// Get entry side (buy for long, sell for short)
    pub fn entry_side(&self) -> String {
        if self.is_short {
            "sell".to_string()
        } else {
            "buy".to_string()
        }
    }
    
    /// Get exit side (sell for long, buy for short)
    pub fn exit_side(&self) -> String {
        if self.is_short {
            "buy".to_string()
        } else {
            "sell".to_string()
        }
    }
    
    /// Get count of canceled exit orders
    pub fn get_canceled_exit_order_count(&self) -> i32 {
        // TODO: Parse from orders JSON
        0
    }
    
    /// Increment canceled exit order count
    pub fn increment_canceled_exit_order_count(&mut self) {
        // TODO: Update in orders JSON
    }
    
    /// Update order fill information
    pub fn update_order_fill(&mut self, _order_id: &str, filled: Decimal, _price: Decimal, fee: Option<crate::exchange::types::Fee>) {
        // TODO: Update order in orders JSON
        // Update trade amounts and fees
        if let Some(ref mut amount) = self.amount {
            *amount += filled;
        } else {
            self.amount = Some(filled);
        }
        
        // Update fee
        if let Some(f) = fee {
            if let Some(ref mut current_fee) = self.fee_open_cost {
                *current_fee += f.cost;
            } else {
                self.fee_open_cost = Some(f.cost);
            }
        }
    }
    
    /// Update order status
    /// Used when cancelling orders
    pub fn update_order_status(&mut self, _order_id: &str, status: &str, filled: Decimal, _price: Decimal) {
        // Update order status in orders JSON
        // For now, just log the update
        // TODO: Parse and update orders JSON
        
        if status == "cancelled" || status == "canceled" {
            // Clear open order ID if this was the open order
            // This is simplified - in reality we need to find the specific order
            if filled == Decimal::ZERO {
                // Order was fully cancelled without any fill
                tracing::debug!("Order {} fully cancelled", _order_id);
            } else {
                // Order was partially filled before cancellation
                tracing::debug!("Order {} partially cancelled with fill: {}", _order_id, filled);
            }
        }
    }
}

/// Order model - represents an exchange order
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: i64,
    pub trade_id: i64,
    pub ft_order_side: String,  // 'buy', 'sell', 'stoploss'
    pub ft_pair: String,
    pub ft_is_open: bool,
    pub order_type: String,     // 'limit', 'market', 'stop_loss_limit'
    pub status: String,         // 'open', 'closed', 'canceled', 'expired'
    pub order_id: String,       // Exchange order ID
    pub price: Option<Decimal>,
    pub average: Option<Decimal>,
    pub amount: Decimal,
    pub filled: Option<Decimal>,
    pub remaining: Option<Decimal>,
    pub cost: Option<Decimal>,
    pub stake_amount: Option<Decimal>,
    pub ft_fee_base: Option<Decimal>,
    pub ft_amount_pre_filled: Option<Decimal>,
    pub ft_cost_pre_filled: Option<Decimal>,
    pub order_timestamp: Option<DateTime<Utc>>,
    pub order_filled_timestamp: Option<DateTime<Utc>>,
    pub ft_is_entry: bool,
    pub ft_fee_rate: Option<Decimal>,
    
    // Additional fields for compatibility
    pub order_date: Option<DateTime<Utc>>,
    pub order_filled_date: Option<DateTime<Utc>>,
    pub side: String,  // 'buy' or 'sell'
    
    /// Order date in UTC - for compatibility with freqtrade
    pub order_date_utc: DateTime<Utc>,
    
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Order {
    /// Check if order is filled
    pub fn is_filled(&self) -> bool {
        self.status == "closed" || self.status == "filled"
    }
    
    /// Check if order is open
    pub fn is_open(&self) -> bool {
        self.ft_is_open && (self.status == "open" || self.status == "new")
    }
    
    /// Check if order is cancelled
    pub fn is_cancelled(&self) -> bool {
        self.status == "canceled" || self.status == "cancelled"
    }
    
    /// Get filled percentage
    pub fn filled_percentage(&self) -> Decimal {
        if let Some(filled) = self.filled {
            if self.amount > Decimal::ZERO {
                (filled / self.amount) * Decimal::from(100)
            } else {
                Decimal::ZERO
            }
        } else {
            Decimal::ZERO
        }
    }
}

/// PairLock model - represents a locked trading pair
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

