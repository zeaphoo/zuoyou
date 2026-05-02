/// Phase 8: Exchange Enhancements
/// Extended exchange functionality including stoploss orders, batch operations,
/// and exchange-specific implementations

use crate::config::Config;
use crate::errors::{Result, ZuoyouError};
use crate::exchange::interface::Exchange;
use crate::exchange::types::Order;
use crate::exchange::ccxt_adapter::CcxtAdapter;
use crate::enums::TradingMode;
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::{info, debug, warn};

/// Enhanced exchange wrapper with additional functionality
pub struct EnhancedExchange {
    inner: CcxtAdapter,
    config: Config,
    markets_cache: Option<Arc<HashMap<String, crate::exchange::types::Market>>>,
    last_market_reload: Option<std::time::Instant>,
    market_reload_interval: std::time::Duration,
}

impl EnhancedExchange {
    pub fn new(config: &Config) -> Result<Self> {
        let inner = CcxtAdapter::from_name(config.exchange.clone())?;
        Ok(Self {
            inner,
            config: config.clone(),
            markets_cache: None,
            last_market_reload: None,
            market_reload_interval: std::time::Duration::from_secs(3600), // 1 hour
        })
    }

    /// Get the inner exchange reference
    pub fn inner(&self) -> &CcxtAdapter {
        &self.inner
    }

    /// Get mutable inner reference
    pub fn inner_mut(&mut self) -> &mut CcxtAdapter {
        &mut self.inner
    }

    // =========================================================================
    // Stoploss Order Management
    // =========================================================================

    /// Fetch a stoploss order from the exchange
    /// Mirrors Freqtrade's fetch_stoploss_order()
    pub async fn fetch_stoploss_order(
        &self,
        order_id: &str,
        pair: &str,
    ) -> Result<Order> {
        debug!("Fetching stoploss order {} for {}", order_id, pair);

        match self.inner.fetch_order(order_id, Some(pair)).await {
            Ok(order) => {
                // Verify it's a stoploss-type order
                if is_stoploss_order_type(&order.order_type) {
                    Ok(order)
                } else {
                    Err(ZuoyouError::Exchange(format!(
                        "Order {} is not a stoploss order (type: {})",
                        order_id, order.order_type
                    )))
                }
            }
            Err(e) => Err(e),
        }
    }

    /// Cancel a stoploss order and return the result
    /// Mirrors Freqtrade's cancel_stoploss_order_with_result()
    pub async fn cancel_stoploss_order_with_result(
        &self,
        order_id: &str,
        pair: &str,
    ) -> Result<Order> {
        info!("Cancelling stoploss order {} for {}", order_id, pair);

        // Fetch the order before cancelling to get its state
        let order_before = self.fetch_stoploss_order(order_id, pair).await;

        // Cancel the order
        self.inner.cancel_order(order_id, Some(pair)).await?;

        // Fetch the order after cancelling to get the final state
        match self.inner.fetch_order(order_id, Some(pair)).await {
            Ok(cancelled_order) => Ok(cancelled_order),
            Err(_) => {
                // If we can't fetch after cancel, use pre-cancel data with cancelled status
                if let Ok(mut order) = order_before {
                    order.status = "canceled".to_string();
                    Ok(order)
                } else {
                    Err(ZuoyouError::Exchange(
                        "Failed to get stoploss order state after cancellation".to_string(),
                    ))
                }
            }
        }
    }

    /// Create a stoploss order on the exchange
    pub async fn create_stoploss_order(
        &self,
        pair: &str,
        amount: Decimal,
        stop_price: Decimal,
        limit_price: Option<Decimal>,
        side: &str,
        leverage: Option<Decimal>,
    ) -> Result<Order> {
        info!(
            "Creating stoploss order for {} - side: {} - amount: {} - stop: {} - limit: {:?}",
            pair, side, amount, stop_price, limit_price
        );

        let order_type = match self.config.trading_mode {
            TradingMode::FUTURES => "stop",
            TradingMode::MARGIN => "stop_loss_limit",
            TradingMode::SPOT => "stop_loss_limit",
        };

        // For stop_loss_limit, we need both stop_price and limit_price
        let price = if order_type == "stop_loss_limit" {
            Some(limit_price.unwrap_or(stop_price))
        } else {
            Some(stop_price)
        };

        // Build exchange-specific parameters
        let mut params: HashMap<String, serde_json::Value> = HashMap::new();
        if self.config.trading_mode == TradingMode::FUTURES {
            params.insert("stopPrice".to_string(), serde_json::json!(stop_price.to_string()));
            params.insert("reduceOnly".to_string(), serde_json::json!(true));
        }

        self.inner.create_order(
            pair,
            order_type,
            side,
            amount,
            price,
            if params.is_empty() { None } else { Some(params) },
            leverage,
            false,
        ).await
    }

    // =========================================================================
    // Batch Operations
    // =========================================================================

    /// Fetch all open orders across all pairs
    /// Mirrors Freqtrade's fetch_orders() when exchange doesn't support it
    pub async fn fetch_all_open_orders(&self) -> Result<Vec<Order>> {
        debug!("Fetching all open orders");

        // Check if exchange supports fetch_orders via exchange_has
        if self.inner.exchange_has("fetchOrders") {
            // Try fetching for all pairs
            let mut all_orders = Vec::new();
            for pair in &self.config.pair_whitelist {
                match self.inner.fetch_open_orders(Some(pair)).await {
                    Ok(orders) => all_orders.extend(orders),
                    Err(e) => warn!("Failed to fetch open orders for {}: {}", pair, e),
                }
            }
            Ok(all_orders)
        } else {
            // Fallback: fetch for each whitelisted pair
            let mut all_orders = Vec::new();
            for pair in &self.config.pair_whitelist {
                match self.inner.fetch_open_orders(Some(pair)).await {
                    Ok(orders) => all_orders.extend(orders),
                    Err(e) => warn!("Failed to fetch open orders for {}: {}", pair, e),
                }
            }
            Ok(all_orders)
        }
    }

    /// Fetch closed orders for a pair
    pub async fn fetch_closed_orders_for_pair(&self, pair: &str) -> Result<Vec<Order>> {
        self.inner.fetch_closed_orders(Some(pair)).await
    }

    // =========================================================================
    // Market Data Management
    // =========================================================================

    /// Get cached markets, reloading if necessary
    pub async fn get_markets_cached(&mut self) -> Result<Arc<HashMap<String, crate::exchange::types::Market>>> {
        let needs_reload = match self.last_market_reload {
            Some(last) => last.elapsed() > self.market_reload_interval,
            None => true,
        };

        if needs_reload {
            self.reload_markets().await?;
        }

        self.markets_cache.clone().ok_or_else(|| {
            ZuoyouError::Exchange("Markets not loaded".to_string())
        })
    }

    /// Reload market data from exchange
    /// Mirrors Freqtrade's reload_markets()
    pub async fn reload_markets(&mut self) -> Result<()> {
        info!("Reloading market data from exchange...");
        let start = std::time::Instant::now();

        let markets_list = self.inner.fetch_markets().await?;

        // Convert to HashMap keyed by symbol
        let mut markets_map: HashMap<String, crate::exchange::types::Market> = HashMap::new();
        for market in markets_list {
            markets_map.insert(market.symbol.clone(), market);
        }

        let markets_arc = Arc::new(markets_map);
        self.markets_cache = Some(markets_arc.clone());
        self.last_market_reload = Some(std::time::Instant::now());

        info!("Markets reloaded in {:?} - {} markets available",
            start.elapsed(), markets_arc.len());

        Ok(())
    }

    /// Get market info for a pair
    pub async fn get_market_info(&mut self, pair: &str) -> Result<crate::exchange::types::Market> {
        self.inner.market(pair).await
    }

    // =========================================================================
    // Exchange Validation
    // =========================================================================

    /// Validate exchange configuration compatibility
    /// Mirrors Freqtrade's validate_config()
    pub async fn validate_config(&self, config: &Config) -> Result<()> {
        info!("Validating exchange configuration...");

        // Check if exchange supports the trading mode
        if config.trading_mode != TradingMode::SPOT {
            if !self.inner.exchange_has("fetchPositions") {
                warn!("Exchange may not fully support futures trading");
            }
        }

        // Check if exchange supports stoploss on exchange
        if config.order_types.as_ref().and_then(|o| o.stoploss_on_exchange).unwrap_or(false) {
            if !self.inner.exchange_has("createStopLossOrder") && !self.inner.exchange_has("createStopOrder") {
                return Err(ZuoyouError::Exchange(format!(
                    "Exchange {} does not appear to support stoploss orders",
                    self.inner.name()
                )));
            }
        }

        // Check if exchange supports order book
        if let Some(ref pricing) = config.entry_pricing {
            if pricing.use_order_book && !self.inner.exchange_has("fetchL2OrderBook") {
                return Err(ZuoyouError::Exchange(format!(
                    "Exchange {} does not support order book",
                    self.inner.name()
                )));
            }
        }

        info!("Exchange configuration validated successfully");
        Ok(())
    }
}

/// Check if an order type is a stoploss type
fn is_stoploss_order_type(order_type: &str) -> bool {
    matches!(
        order_type,
        "stop_loss" | "stop_loss_limit" | "stop" | "stop_market" |
        "take_profit" | "take_profit_limit" | "take_profit_market"
    )
}

/// Exchange feature flags for capability detection
#[derive(Debug, Clone)]
pub struct EnhancedExchangeFeatures {
    pub spot: bool,
    pub margin: bool,
    pub futures: bool,
    pub stoploss_on_exchange: bool,
    pub order_book: bool,
    pub fetch_orders: bool,
    pub fetch_my_trades: bool,
    pub fetch_trades: bool,
    pub reduce_only_orders: bool,
}

impl EnhancedExchangeFeatures {
    /// Detect features from an exchange
    pub fn detect(exchange: &CcxtAdapter) -> Self {
        Self {
            spot: exchange.exchange_has("spot"),
            margin: exchange.exchange_has("margin"),
            futures: exchange.exchange_has("future") || exchange.exchange_has("swap"),
            stoploss_on_exchange: exchange.exchange_has("createStopLossOrder") || exchange.exchange_has("createStopOrder"),
            order_book: exchange.exchange_has("fetchL2OrderBook"),
            fetch_orders: exchange.exchange_has("fetchOrders"),
            fetch_my_trades: exchange.exchange_has("fetchMyTrades"),
            fetch_trades: exchange.exchange_has("fetchTrades"),
            reduce_only_orders: exchange.exchange_has("reduceOnly"),
        }
    }

    /// Print feature summary
    pub fn summary(&self) -> String {
        format!(
            "spot: {}, margin: {}, futures: {}, stoploss_on_exchange: {}, \
             order_book: {}, fetch_orders: {}",
            self.spot, self.margin, self.futures,
            self.stoploss_on_exchange, self.order_book,
            self.fetch_orders
        )
    }
}
