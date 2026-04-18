use crate::errors::Result;
use crate::exchange::Order;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{info, debug, warn};
use rust_decimal::Decimal;

/// Order states
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum OrderStatus {
    Pending,
    Open,
    PartiallyFilled,
    Filled,
    Cancelled,
    Expired,
    Rejected,
}

/// Order types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderRecord {
    pub id: String,
    pub pair: String,
    pub side: Order,  // Buy or Sell
    pub order_type: String, // limit, market, stoploss, etc.
    pub status: OrderStatus,
    pub price: Decimal,
    pub amount: Decimal,
    pub filled: Decimal,
    pub remaining: Decimal,
    pub cost: Decimal,
    pub fee: Option<OrderFee>,
    pub timestamp: i64,
    pub last_updated: i64,
    pub ft_order_tag: Option<String>,
    pub ft_is_open: bool,
}

/// Order fee
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderFee {
    pub currency: String,
    pub cost: Decimal,
    pub rate: Option<Decimal>,
}

/// Order manager - manages complete order lifecycle
#[allow(dead_code)]
pub struct OrderManager {
    orders: HashMap<String, OrderRecord>,
    pair_orders: HashMap<String, Vec<String>>, // pair -> order_ids
    max_open_orders: usize,
}

impl OrderManager {
    pub fn new(max_open_orders: usize) -> Self {
        Self {
            orders: HashMap::new(),
            pair_orders: HashMap::new(),
            max_open_orders,
        }
    }
    
    /// Create a new order
    pub fn create_order(
        &mut self,
        pair: &str,
        side: Order,
        order_type: &str,
        amount: Decimal,
        price: Decimal,
        ft_order_tag: Option<String>,
    ) -> Result<String> {
        let order_id = format!("order_{}_{}", pair, chrono::Utc::now().timestamp_millis());
        let now = chrono::Utc::now().timestamp_millis();
        
        let cost = amount * price;
        
        debug!("Creating order: {} - {:?} {} @ {}", order_id, side, amount, price);
        
        let order = OrderRecord {
            id: order_id.clone(),
            pair: pair.to_string(),
            side,
            order_type: order_type.to_string(),
            status: OrderStatus::Open,
            price,
            amount,
            filled: Decimal::ZERO,
            remaining: amount,
            cost,
            fee: None,
            timestamp: now,
            last_updated: now,
            ft_order_tag,
            ft_is_open: true,
        };
        
        self.pair_orders.entry(pair.to_string()).or_insert_with(Vec::new).push(order_id.clone());
        self.orders.insert(order_id.clone(), order);
        
        Ok(order_id)
    }
    
    /// Update order status
    pub fn update_order(&mut self, order_id: &str, update: OrderUpdate) -> Result<()> {
        if let Some(order) = self.orders.get_mut(order_id) {
            if let Some(status) = update.status {
                order.status = status.clone();
                if status != OrderStatus::Open && status != OrderStatus::PartiallyFilled {
                    order.ft_is_open = false;
                }
            }
            
            if let Some(filled) = update.filled {
                order.filled = filled;
                order.remaining = order.amount - order.filled;
                
                if order.filled > Decimal::ZERO && order.filled < order.amount {
                    order.status = OrderStatus::PartiallyFilled;
                } else if order.filled == order.amount {
                    order.status = OrderStatus::Filled;
                    order.ft_is_open = false;
                    info!("Order {} filled completely", order_id);
                }
            }
            
            if let Some(fee) = update.fee {
                order.fee = Some(fee);
            }
            
            order.last_updated = chrono::Utc::now().timestamp_millis();
            
            debug!("Order {} updated", order_id);
        } else {
            warn!("Order {} not found", order_id);
        }
        
        Ok(())
    }
    
    /// Get order by ID
    pub fn get_order(&self, order_id: &str) -> Option<&OrderRecord> {
        self.orders.get(order_id)
    }
    
    /// Get mutable order
    pub fn get_order_mut(&mut self, order_id: &str) -> Option<&mut OrderRecord> {
        self.orders.get_mut(order_id)
    }
    
    /// Get open orders for a pair
    pub fn get_open_orders(&self, pair: &str) -> Vec<&OrderRecord> {
        if let Some(order_ids) = self.pair_orders.get(pair) {
            order_ids.iter()
                .filter_map(|id| self.orders.get(id))
                .filter(|order| order.ft_is_open)
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// Get all open orders
    pub fn get_all_open_orders(&self) -> Vec<&OrderRecord> {
        self.orders.values()
            .filter(|order| order.ft_is_open)
            .collect()
    }
    
    /// Cancel an order
    pub fn cancel_order(&mut self, order_id: &str) -> Result<()> {
        if let Some(order) = self.orders.get_mut(order_id) {
            if !order.ft_is_open {
                warn!("Cannot cancel non-open order: {}", order_id);
                return Ok(());
            }
            
            order.status = OrderStatus::Cancelled;
            order.ft_is_open = false;
            order.last_updated = chrono::Utc::now().timestamp_millis();
            
            info!("Order {} cancelled", order_id);
        }
        
        Ok(())
    }
    
    /// Check order timeout
    pub fn check_order_timeouts(&mut self, timeout_ms: i64) -> Vec<String> {
        let now = chrono::Utc::now().timestamp_millis();
        let mut timed_out = Vec::new();
        
        for (order_id, order) in self.orders.iter_mut() {
            if order.ft_is_open && (now - order.timestamp) > timeout_ms {
                warn!("Order {} timed out after {}ms", order_id, timeout_ms);
                order.status = OrderStatus::Expired;
                order.ft_is_open = false;
                timed_out.push(order_id.clone());
            }
        }
        
        timed_out
    }
    
    /// Count open orders for a pair
    pub fn count_open_orders(&self, pair: &str) -> usize {
        self.get_open_orders(pair).len()
    }
    
    /// Get total orders
    pub fn order_count(&self) -> usize {
        self.orders.len()
    }
    
    /// Get open order count
    pub fn open_order_count(&self) -> usize {
        self.orders.values().filter(|o| o.ft_is_open).count()
    }
}

/// Order update
#[derive(Debug, Clone)]
pub struct OrderUpdate {
    pub status: Option<OrderStatus>,
    pub filled: Option<Decimal>,
    pub remaining: Option<Decimal>,
    pub price: Option<Decimal>,
    pub fee: Option<OrderFee>,
}

impl OrderUpdate {
    pub fn new() -> Self {
        Self {
            status: None,
            filled: None,
            remaining: None,
            price: None,
            fee: None,
        }
    }
    
    pub fn with_status(mut self, status: OrderStatus) -> Self {
        self.status = Some(status);
        self
    }
    
    pub fn with_filled(mut self, filled: Decimal) -> Self {
        self.filled = Some(filled);
        self
    }
    
    pub fn with_fee(mut self, fee: OrderFee) -> Self {
        self.fee = Some(fee);
        self
    }
}

/// Order pricing strategy
pub enum PricingStrategy {
    /// Use order book
    OrderBook {
        price_side: String, // same, other, now
        order_book_top: usize,
        check_depth: bool,
        bids_to_ask_delta: f64,
    },
    /// Use last price
    LastPrice {
        price_last_balance: f64,
    },
    /// Use custom price
    Custom(Decimal),
}

impl PricingStrategy {
    /// Calculate entry price
    pub async fn calculate_entry_price(
        &self,
        current_price: Decimal,
        order_book_data: Option<OrderBookData>,
    ) -> Decimal {
        match self {
            PricingStrategy::OrderBook { price_side, order_book_top, .. } => {
                if let Some(ob) = order_book_data {
                    match price_side.as_str() {
                        "same" => {
                            // Use same side as order (bid for buy, ask for sell)
                            if *order_book_top > 0 && *order_book_top <= ob.bids.len() {
                                ob.bids[*order_book_top - 1].price
                            } else {
                                current_price
                            }
                        },
                        "other" => {
                            // Use other side (ask for buy, bid for sell)
                            if *order_book_top > 0 && *order_book_top <= ob.asks.len() {
                                ob.asks[*order_book_top - 1].price
                            } else {
                                current_price
                            }
                        },
                        "now" => {
                            // Use current market price
                            current_price
                        },
                        _ => current_price,
                    }
                } else {
                    current_price
                }
            },
            PricingStrategy::LastPrice { price_last_balance: _ } => {
                current_price
            },
            PricingStrategy::Custom(price) => *price,
        }
    }
}

/// Order book data
#[derive(Debug, Clone)]
pub struct OrderBookData {
    pub bids: Vec<OrderBookEntry>,
    pub asks: Vec<OrderBookEntry>,
    pub timestamp: i64,
}

#[derive(Debug, Clone)]
pub struct OrderBookEntry {
    pub price: Decimal,
    pub amount: Decimal,
}
