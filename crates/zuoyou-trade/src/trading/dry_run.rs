/// Dry-run mode implementation
/// In dry-run mode, trades are simulated without actual exchange orders
use crate::config::Config;
use crate::errors::Result;
use rust_decimal::Decimal;
use tracing::info;

/// Dry-run order tracker
#[derive(Debug, Clone)]
pub struct DryRunOrder {
    pub pair: String,
    pub side: String,
    pub amount: Decimal,
    pub price: Decimal,
    pub timestamp: i64,
    pub filled: bool,
}

/// Dry-run manager
pub struct DryRunManager {
    pub config: Config,
    pub orders: Vec<DryRunOrder>,
}

impl DryRunManager {
    pub fn new(config: Config) -> Self {
        info!("Dry-run manager initialized");
        Self {
            config,
            orders: Vec::new(),
        }
    }

    /// Simulate order execution
    pub fn simulate_order(&mut self, pair: &str, side: &str, amount: Decimal, price: Decimal) -> Result<DryRunOrder> {
        let order = DryRunOrder {
            pair: pair.to_string(),
            side: side.to_string(),
            amount,
            price,
            timestamp: chrono::Utc::now().timestamp_millis(),
            filled: true, // In dry-run, orders fill immediately
        };
        info!("Dry-run {} order: {} {} @ {}", side, pair, amount, price);
        self.orders.push(order.clone());
        Ok(order)
    }
}
