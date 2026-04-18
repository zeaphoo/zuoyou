/// Order model
/// 
/// Re-export Order from models module for consistency
pub use crate::persistence::models::Order;

use rust_decimal::Decimal;
use chrono::{DateTime, Utc};

/// Order filter for querying orders
#[derive(Debug, Clone, Default)]
pub struct OrderFilter {
    pub pair: Option<String>,
    pub side: Option<String>,
    pub status: Option<String>,
    pub from_timestamp: Option<DateTime<Utc>>,
    pub to_timestamp: Option<DateTime<Utc>>,
}

/// Order statistics
#[derive(Debug, Clone)]
pub struct OrderStats {
    pub total_orders: i64,
    pub open_orders: i64,
    pub closed_orders: i64,
    pub canceled_orders: i64,
    pub total_volume: Decimal,
    pub total_fees: Decimal,
}
