/// Phase 3: Exit Management
/// Handles all exit evaluation, execution, and reason caching
use crate::config::Config;
use crate::enums::TradingMode;
use crate::errors::{Result, ZuoyouError};
use crate::exchange::interface::Exchange;
use crate::exchange::types::Order as ExchangeOrder;
use crate::persistence::models::Trade;
use crate::persistence::trade::TradeRepository;
use crate::strategy::interface::{ExitCheckTuple, ExitType, IStrategy};
use crate::trading::executor::{OrderExecutor, ExitParams};
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, debug, warn, error};

/// Exit reason cache - prevents duplicate exit evaluations
/// Mirrors Freqtrade's _exit_reason_cache
pub struct ExitReasonCache {
    cache: HashMap<i64, ExitReasonEntry>,
}

#[derive(Debug, Clone)]
pub struct ExitReasonEntry {
    pub exit_type: String,
    pub exit_reason: String,
    pub evaluated_at: chrono::DateTime<chrono::Utc>,
    pub price: Decimal,
    pub profit: Decimal,
}

impl ExitReasonCache {
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    /// Check if an exit reason has already been evaluated for this trade
    /// Prevents duplicate exit evaluations within the same iteration
    pub fn contains(&self, trade_id: i64) -> bool {
        self.cache.contains_key(&trade_id)
    }

    /// Store an exit reason
    pub fn insert(
        &mut self,
        trade_id: i64,
        exit_type: &str,
        exit_reason: &str,
        price: Decimal,
        profit: Decimal,
    ) {
        self.cache.insert(
            trade_id,
            ExitReasonEntry {
                exit_type: exit_type.to_string(),
                exit_reason: exit_reason.to_string(),
                evaluated_at: chrono::Utc::now(),
                price,
                profit,
            },
        );
    }

    /// Remove an entry from the cache
    pub fn remove(&mut self, trade_id: i64) {
        self.cache.remove(&trade_id);
    }

    /// Clear all entries older than the specified duration
    pub fn cleanup_old_entries(&mut self, max_age_secs: i64) {
        let now = chrono::Utc::now();
        self.cache.retain(|_, entry| {
            (now - entry.evaluated_at).num_seconds() < max_age_secs
        });
    }

    /// Clear all entries
    pub fn clear(&mut self) {
        self.cache.clear();
    }

    /// Get entry for a trade
    pub fn get(&self, trade_id: i64) -> Option<&ExitReasonEntry> {
        self.cache.get(&trade_id)
    }
}

impl Default for ExitReasonCache {
    fn default() -> Self {
        Self::new()
    }
}

/// Exit manager - handles all exit evaluation and execution
pub struct ExitManager {
    config: Config,
    exchange: Arc<dyn Exchange>,
    strategy: Arc<dyn IStrategy>,
    executor: Arc<OrderExecutor>,
    trade_repo: TradeRepository,
    exit_reason_cache: RwLock<ExitReasonCache>,
    trades: Arc<RwLock<Vec<Trade>>>,
}

impl ExitManager {
    pub fn new(
        config: Config,
        exchange: Arc<dyn Exchange>,
        strategy: Arc<dyn IStrategy>,
        executor: Arc<OrderExecutor>,
        trade_repo: TradeRepository,
        trades: Arc<RwLock<Vec<Trade>>>,
    ) -> Self {
        Self {
            config,
            exchange,
            strategy,
            executor,
            trade_repo,
            exit_reason_cache: RwLock::new(ExitReasonCache::new()),
            trades,
        }
    }

    /// Check and execute exit for a single trade
    /// Mirrors Freqtrade's _check_and_execute_exit()
    pub async fn check_and_execute_exit(
        &self,
        trade: &mut Trade,
        current_rate: Decimal,
    ) -> Result<bool> {
        let current_time = chrono::Utc::now();

        // Skip if already has a closing order
        if trade.closing_order_id.is_some() {
            debug!("Trade {} already has a closing order, skipping", trade.id);
            return Ok(false);
        }

        // Get current data for analysis
        let current_profit = trade.calc_profit_ratio(current_rate);

        // Check if pair is locked
        if self.strategy.is_pair_locked(&trade.pair, current_time, trade.trade_direction()) {
            debug!("Pair {} is locked, skipping exit check", trade.pair);
            return Ok(false);
        }

        // Get exit signals from strategy
        let exits = self.strategy.should_exit(
            trade,
            current_rate,
            current_time,
            false, // enter signal - needs to be set from dataframe analysis
            false, // exit signal - needs to be set from dataframe analysis
        );

        // Process each exit reason
        for exit_tuple in exits {
            let should_execute = match &exit_tuple.exit_type {
                ExitType::StopLoss | ExitType::TrailingStopLoss | ExitType::Liquidation => {
                    // Stoploss exits should always execute
                    true
                }
                ExitType::Roi => {
                    // ROI exits should execute if not ignoring ROI
                    !self.should_skip_roi_exit(trade, current_profit, current_time)
                }
                ExitType::ExitSignal => {
                    // Exit signal - respect exit_profit_only and exit_profit_offset
                    self.should_execute_exit_signal(trade, current_profit)
                }
                ExitType::CustomExit(_) => {
                    // Custom exit - always execute (strategy decided)
                    true
                }
                ExitType::ForceExit | ExitType::EmergencyExit => {
                    // Force exits should always execute
                    true
                }
                _ => false,
            };

            if should_execute {
                // Build exit reason string
                let exit_reason_str = self.build_exit_reason(&exit_tuple);

                info!(
                    "Executing exit for trade {} - pair: {} - reason: {} - profit: {:.4}",
                    trade.id, trade.pair, exit_reason_str, current_profit
                );

                // Get adjusted exit price
                let exit_price = self.get_adjusted_exit_price(trade, current_rate, current_time).await;

                // Execute the exit
                let params = ExitParams {
                    trade: trade.clone(),
                    limit: Some(exit_price),
                    exit_reason: exit_reason_str.clone(),
                    ordertype: Some(self.strategy.order_types_exit()),
                    exit_tag: exit_tuple.exit_reason.clone(),
                    sub_trade_amt: None,
                };

                match self.executor.execute_trade_exit(&params).await {
                    Ok(success) => {
                        if success {
                            // Cache the exit reason
                            self.exit_reason_cache.write().await.insert(
                                trade.id,
                                &exit_reason_str,
                                &exit_reason_str,
                                current_rate,
                                current_profit,
                            );

                            // Persist trade state
                            if let Err(e) = self.trade_repo.commit(trade).await {
                                error!("Failed to persist trade after exit: {}", e);
                            }

                            return Ok(true);
                        }
                    }
                    Err(e) => {
                        error!("Failed to execute exit for trade {}: {}", trade.id, e);
                    }
                }
            }
        }

        Ok(false)
    }

    /// Handle stoploss on exchange
    /// Mirrors Freqtrade's handle_stoploss_on_exchange()
    pub async fn handle_stoploss_on_exchange(&self, trade: &mut Trade) -> Result<bool> {
        if !trade.stoploss_on_exchange {
            return Ok(false);
        }

        let current_time = chrono::Utc::now();

        // Check if stoploss order on exchange was triggered
        if let Some(ref order_id) = trade.stoploss_on_exchange_id {
            match self.exchange.fetch_order(order_id, Some(&trade.pair)).await {
                Ok(order) => {
                    if order.status == "closed" || order.status == "filled" {
                        // Stoploss was triggered
                        info!(
                            "Stoploss on exchange triggered for trade {} - pair: {}",
                            trade.id, trade.pair
                        );

                        let filled_price = order.price.unwrap_or(
                            trade.stop_loss.unwrap_or(trade.open_rate)
                        );
                        let _current_profit = trade.calc_profit_ratio(filled_price);

                        // Update trade state
                        let closing_order = Some(order_id.clone());
                        trade.close_rate = Some(filled_price);
                        trade.close_timestamp = Some(current_time);
                        trade.is_open = false;
                        trade.exit_reason = Some("stoploss_on_exchange".to_string());
                        trade.stoploss_on_exchange_id = None;
                        trade.stoploss_on_exchange_price = None;
                        trade.closing_order_id = closing_order;
                        trade.nr_of_successful_exits += 1;

                        // Persist
                        if let Err(e) = self.trade_repo.commit(trade).await {
                            error!("Failed to persist trade after stoploss execution: {}", e);
                        }

                        return Ok(true);
                    }
                }
                Err(_) => {
                    // Order not found - might have been cancelled or never created
                    warn!(
                        "Stoploss order {} not found on exchange for trade {}",
                        order_id, trade.id
                    );
                    trade.stoploss_on_exchange_id = None;
                }
            }
        }

        // Check if we need to update stoploss on exchange
        // If current stoploss differs from the on-exchange order price, update it
        if let Some(ref order_id) = trade.stoploss_on_exchange_id {
            if let Some(sl_price) = trade.stop_loss {
                if let Some(current_sl_price) = trade.stoploss_on_exchange_price {
                    let price_diff = if current_sl_price > Decimal::ZERO {
                        ((sl_price - current_sl_price).abs() / current_sl_price) * Decimal::from(100)
                    } else {
                        Decimal::from(100)
                    };

                    if price_diff > Decimal::try_from(0.1).unwrap_or(Decimal::ZERO) {
                        // Price difference > 0.1%, update stoploss
                        info!(
                            "Updating stoploss on exchange for trade {} - old: {}, new: {}",
                            trade.id, current_sl_price, sl_price
                        );

                        // Cancel old stoploss order
                        if let Err(e) = self.exchange.cancel_order(order_id, Some(&trade.pair)).await {
                            warn!("Failed to cancel old stoploss order: {}", e);
                        }

                        // Create new stoploss order
                        self.create_stoploss_on_exchange(trade).await?;
                    }
                }
            }
        } else {
            // No stoploss order on exchange, create one
            self.create_stoploss_on_exchange(trade).await?;
        }

        Ok(false)
    }

    /// Create stoploss order on exchange
    async fn create_stoploss_on_exchange(&self, trade: &mut Trade) -> Result<()> {
        let stoploss_price = match trade.stop_loss {
            Some(sl) => sl,
            None => {
                warn!("No stoploss price for trade {}", trade.id);
                return Ok(());
            }
        };

        let amount = trade.amount.unwrap_or(Decimal::ZERO);
        if amount <= Decimal::ZERO {
            warn!("Invalid amount for stoploss order on trade {}", trade.id);
            return Ok(());
        }

        let side = if trade.is_short { "buy" } else { "sell" };
        let order_type = match self.config.trading_mode {
            TradingMode::FUTURES => "stop",
            _ => "stop_loss_limit",
        };

        match self.exchange.create_order(
            &trade.pair,
            order_type,
            side,
            amount,
            Some(stoploss_price),
            None,
            Some(trade.leverage),
            false,
        ).await {
            Ok(order) => {
                info!(
                    "Stoploss on exchange created for trade {} @ {}",
                    trade.id, stoploss_price
                );
                trade.stoploss_on_exchange_id = Some(order.id.clone());
                trade.stoploss_on_exchange_price = Some(stoploss_price);
                Ok(())
            }
            Err(e) => {
                warn!("Failed to create stoploss on exchange for trade {}: {}", trade.id, e);
                trade.stoploss_on_exchange = false;
                Err(ZuoyouError::Exchange(format!(
                    "Failed to create stoploss on exchange: {}",
                    e
                )))
            }
        }
    }

    /// Cancel stoploss on exchange
    pub async fn cancel_stoploss_on_exchange(&self, trade: &mut Trade) -> Result<()> {
        if let Some(ref order_id) = trade.stoploss_on_exchange_id {
            match self.exchange.cancel_order(order_id, Some(&trade.pair)).await {
                Ok(_) => {
                    info!(
                        "Cancelled stoploss on exchange for trade {}",
                        trade.id
                    );
                    trade.stoploss_on_exchange_id = None;
                    trade.stoploss_on_exchange_price = None;
                }
                Err(e) => {
                    warn!(
                        "Failed to cancel stoploss on exchange for trade {}: {}",
                        trade.id, e
                    );
                }
            }
        }
        Ok(())
    }

    /// Determine if ROI exit should be skipped
    fn should_skip_roi_exit(
        &self,
        trade: &Trade,
        _current_profit: Decimal,
        current_time: chrono::DateTime<chrono::Utc>,
    ) -> bool {
        // If ignore_roi_if_entry_signal is true and entry signal is present, skip ROI
        if self.strategy.ignore_roi_if_entry_signal() {
            // Check if entry signal is present - this requires dataframe analysis
            // For now, we don't skip ROI exit unless we have entry signal info
            return false;
        }

        // If trade duration is very short, might want to wait
        let duration = trade.get_duration_minutes(current_time);
        if duration < 1 {
            // Less than 1 minute, skip ROI to avoid noise
            return true;
        }

        false
    }

    /// Determine if exit signal should be executed based on profit conditions
    fn should_execute_exit_signal(&self, _trade: &Trade, current_profit: Decimal) -> bool {
        if self.strategy.exit_profit_only() {
            let offset = Decimal::try_from(self.strategy.exit_profit_offset())
                .unwrap_or(Decimal::ZERO);
            current_profit > offset
        } else {
            true
        }
    }

    /// Get adjusted exit price from strategy
    async fn get_adjusted_exit_price(
        &self,
        trade: &Trade,
        proposed_rate: Decimal,
        current_time: chrono::DateTime<chrono::Utc>,
    ) -> Decimal {
        let current_profit = trade.calc_profit_ratio(proposed_rate);

        self.strategy.custom_exit_price(
            &trade.pair,
            trade,
            current_time,
            proposed_rate,
            current_profit,
            None,
        )
    }

    /// Build exit reason string for logging and recording
    fn build_exit_reason(&self, exit_tuple: &ExitCheckTuple) -> String {
        match &exit_tuple.exit_type {
            ExitType::StopLoss => "stop_loss".to_string(),
            ExitType::TrailingStopLoss => "trailing_stop_loss".to_string(),
            ExitType::Roi => "roi".to_string(),
            ExitType::ExitSignal => "exit_signal".to_string(),
            ExitType::CustomExit(Some(reason)) => {
                let mut r = reason.clone();
                if r.len() > 64 {
                    r.truncate(64);
                }
                format!("custom_exit:{}", r)
            }
            ExitType::CustomExit(None) => "custom_exit".to_string(),
            ExitType::ForceExit => "force_exit".to_string(),
            ExitType::EmergencyExit => "emergency_exit".to_string(),
            ExitType::Liquidation => "liquidation".to_string(),
            ExitType::PartialExit => "partial_exit".to_string(),
            ExitType::Timeout => "timeout".to_string(),
            ExitType::None => "none".to_string(),
        }
    }

    /// Get exit reason cache reference
    pub fn exit_reason_cache(&self) -> &RwLock<ExitReasonCache> {
        &self.exit_reason_cache
    }

    /// Handle trade exit completion (post-exit processing)
    pub async fn on_trade_exit_completed(
        &self,
        trade: &Trade,
        exit_reason: &str,
    ) -> Result<()> {
        info!(
            "Trade {} completed - pair: {} - exit_reason: {} - profit: {:.4}",
            trade.id,
            trade.pair,
            exit_reason,
            trade.calc_close_profit_ratio().unwrap_or(Decimal::ZERO)
        );

        // Lock pair temporarily after exit (cooldown protection)
        // This will be handled by the protection manager

        // Remove from exit reason cache
        self.exit_reason_cache.write().await.remove(trade.id);

        // Persist final trade state
        if let Err(e) = self.trade_repo.commit(trade).await {
            error!("Failed to persist closed trade: {}", e);
        }

        Ok(())
    }

    /// Handle insufficient funds during exit
    /// Mirrors Freqtrade's handle_insufficient_funds()
    pub async fn handle_insufficient_funds(&self, trade: &Trade) -> Result<()> {
        warn!(
            "Insufficient funds for trade {} - pair: {}. Attempting emergency exit...",
            trade.id, trade.pair
        );

        // Get current price
        let current_rate = match self.exchange.get_rate(&trade.pair, "exit", trade.is_short, true).await {
            Ok(rate) => rate,
            Err(e) => {
                error!("Cannot get price for emergency exit: {}", e);
                return Err(ZuoyouError::PricingError("Cannot determine exit price".to_string()));
            }
        };

        let params = ExitParams {
            trade: trade.clone(),
            limit: Some(current_rate),
            exit_reason: "insufficient_funds".to_string(),
            ordertype: Some("market".to_string()), // Use market for emergency
            exit_tag: None,
            sub_trade_amt: None,
        };

        match self.executor.execute_trade_exit(&params).await {
            Ok(_) => {
                info!("Emergency exit executed for trade {} due to insufficient funds", trade.id);
                Ok(())
            }
            Err(e) => {
                error!("Emergency exit failed for trade {}: {}", trade.id, e);
                Err(e)
            }
        }
    }

    /// Handle on-exchange orders (orders that exist on exchange but not in our system)
    /// Mirrors Freqtrade's handle_onexchange_order()
    pub async fn handle_onexchange_order(
        &self,
        pair: &str,
        order: &ExchangeOrder,
    ) -> Result<()> {
        info!("Handling on-exchange order for {} - id: {}", pair, order.id);

        // Try to find associated trade
        let trades = self.trades.read().await;
        let associated_trade = trades.iter()
            .find(|t| t.is_open && t.pair == pair)
            .cloned();

        drop(trades);

        if let Some(trade) = associated_trade {
            // Order belongs to an existing trade
            if order.status == "closed" || order.status == "filled" {
                // Order was filled while bot was offline
                info!("On-exchange order {} was filled - updating trade {}", order.id, trade.id);
            } else if order.status == "canceled" || order.status == "cancelled" {
                // Order was cancelled
                info!("On-exchange order {} was cancelled - updating trade {}", order.id, trade.id);
            }
        } else {
            // No associated trade - log and potentially cancel
            warn!(
                "On-exchange order {} for {} has no associated trade. Consider cancelling.",
                order.id, pair
            );

            if self.config.cancel_open_orders_on_exit {
                if let Err(e) = self.exchange.cancel_order(&order.id, Some(pair)).await {
                    warn!("Failed to cancel orphaned order {}: {}", order.id, e);
                }
            }
        }

        Ok(())
    }
}
