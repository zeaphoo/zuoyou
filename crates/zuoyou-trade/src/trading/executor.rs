use crate::config::Config;
use crate::errors::{ZuoyouError, Result};
use crate::exchange::interface::Exchange;
use crate::exchange::types::Order as ExchangeOrder;
use crate::persistence::models::Trade;
use crate::strategy::interface::IStrategy;
use crate::wallet::manager::Wallets;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::{info, warn, error};

/// Entry execution mode - mirrors Freqtrade's EntryExecuteMode
#[derive(Debug, Clone, PartialEq)]
pub enum EntryMode {
    /// Initial entry - new trade
    Initial,
    /// Position adjustment - DCA
    PosAdjust,
    /// Replace existing order
    Replace,
}

/// Entry execution parameters - mirrors Freqtrade's execute_entry signature
#[derive(Debug, Clone)]
pub struct EntryParams {
    pub pair: String,
    pub stake_amount: Decimal,
    pub price: Option<Decimal>,
    pub is_short: bool,
    pub ordertype: Option<String>,
    pub enter_tag: Option<String>,
    pub trade: Option<Trade>, // For position adjustment
    pub mode: EntryMode,
    pub leverage: Option<Decimal>,
}

/// Exit execution parameters
#[derive(Debug, Clone)]
pub struct ExitParams {
    pub trade: Trade,
    pub limit: Option<Decimal>,
    pub exit_reason: String,
    pub ordertype: Option<String>,
    pub exit_tag: Option<String>,
    pub sub_trade_amt: Option<Decimal>, // For partial exit
}

/// Order executor - mirrors FreqtradeBot's order execution logic
pub struct OrderExecutor {
    config: Config,
    exchange: Arc<dyn Exchange>,
    strategy: Arc<dyn IStrategy>,
    wallets: Arc<Wallets>,
}

impl OrderExecutor {
    pub fn new(
        config: Config,
        exchange: Arc<dyn Exchange>,
        strategy: Arc<dyn IStrategy>,
        wallets: Arc<Wallets>,
    ) -> Self {
        Self {
            config,
            exchange,
            strategy,
            wallets,
        }
    }

    /// Execute entry order - mirrors FreqtradeBot.execute_entry() exactly
    ///
    /// Returns true if entry order was created successfully, false otherwise
    pub async fn execute_entry(&self, params: &EntryParams) -> Result<bool> {
        info!(
            "Executing entry for {} - mode: {:?}, stake: {}, is_short: {}",
            params.pair, params.mode, params.stake_amount, params.is_short
        );

        let current_time = Utc::now();
        let time_in_force = self.strategy.order_time_in_force_entry();
        let side = if params.is_short { "sell" } else { "buy" };
        let trade_side = if params.is_short { "short" } else { "long" };
        let pos_adjust = matches!(params.mode, EntryMode::PosAdjust);

        // Step 1: Get valid entry price and stake amount
        let (enter_limit_requested, stake_amount, leverage) = self
            .get_valid_enter_price_and_stake(params, &current_time)
            .await?;

        if stake_amount <= Decimal::ZERO {
            warn!("Invalid stake amount for {}", params.pair);
            return Ok(false);
        }

        info!(
            "Validated entry: price={}, stake={}, leverage={}",
            enter_limit_requested, stake_amount, leverage
        );

        // Step 2: Calculate amount with precision handling
        let _raw_amount = if enter_limit_requested > Decimal::ZERO {
            (stake_amount / enter_limit_requested) * leverage
        } else {
            warn!("Invalid entry price for {}", params.pair);
            return Ok(false);
        };

        // Apply amount precision
        let amount = self.calculate_amount_with_precision(
            stake_amount * leverage,
            enter_limit_requested,
            &params.pair,
        );

        // Apply price precision
        let enter_limit_requested = self.calculate_price_with_precision(enter_limit_requested, &params.pair);

        let order_type = params.ordertype.clone()
            .unwrap_or_else(|| self.strategy.order_types_entry());

        // Step 3: Confirm trade entry (only for initial mode)
        if matches!(params.mode, EntryMode::Initial)
            && !self.strategy.confirm_trade_entry(
                &params.pair,
                &order_type,
                amount,
                enter_limit_requested,
                &time_in_force,
                current_time,
                params.enter_tag.as_deref(),
                trade_side,
            )
        {
            info!("User denied entry for {}", params.pair);
            return Ok(false);
        }

        // Step 4: Check for similar open orders
        if let Some(ref existing_trade) = params.trade
            && self.handle_similar_open_order(existing_trade, enter_limit_requested, amount, side).await {
                return Ok(false);
            }

        // Step 5: Create order on exchange
        let order = self.exchange.create_order(
            &params.pair,
            &order_type,
            side,
            amount,
            Some(enter_limit_requested),
            None,
            Some(leverage),
            params.trade.is_none(), // initial_order = true if no existing trade
        ).await?;

        let order_id = order.id.clone();
        let order_status = order.status.clone();
        info!("Order {} created for {} - status: {}", order_id, params.pair, order_status);

        // Step 6: Handle order status
        let _amount_requested = amount;
        let mut enter_limit_filled_price = enter_limit_requested;
        let mut filled_amount = amount;

        match order_status.as_str() {
            "expired" | "rejected" => {
                let filled = order.filled.unwrap_or(Decimal::ZERO);
                if filled == Decimal::ZERO {
                    warn!("{} {} order for {} is {} - zero amount filled",
                        if params.is_short { "Short" } else { "Long" },
                        time_in_force, params.pair, order_status);
                    return Ok(false);
                } else {
                    // Partially filled
                    warn!("{} {} order for {} is {} - {} / {} filled",
                        if params.is_short { "Short" } else { "Long" },
                        time_in_force, params.pair, order_status,
                        filled, order.amount);
                    filled_amount = filled;
                    enter_limit_filled_price = order.average.unwrap_or(order.price.unwrap_or(enter_limit_requested));
                }
            }
            "closed" | "filled" => {
                // Fully filled immediately (FOK orders)
                filled_amount = order.filled.unwrap_or(order.amount);
                enter_limit_filled_price = order.average.unwrap_or(order.price.unwrap_or(enter_limit_requested));
            }
            _ => {}
        }

        // Step 7: Get fee
        let fee = self.exchange.get_fee(&params.pair, "maker").await.unwrap_or(Decimal::try_from(0.001).unwrap_or(Decimal::ZERO));
        let _base_currency = self.exchange.get_pair_base_currency(&params.pair).await?;

        // Step 8: Get funding fees (for futures)
        let funding_fees = if self.config.trading_mode == crate::enums::TradingMode::FUTURES {
            self.exchange.get_funding_fees(
                &params.pair,
                if let Some(ref trade) = params.trade {
                    filled_amount + trade.amount.unwrap_or(Decimal::ZERO)
                } else {
                    filled_amount
                },
                params.is_short,
                if let Some(ref trade) = params.trade {
                    trade.date_last_filled_utc(&[]).unwrap_or(current_time)
                } else {
                    current_time
                },
            ).await.unwrap_or(Decimal::ZERO)
        } else {
            Decimal::ZERO
        };

        // Step 9: Create or update trade
        let mut trade = if params.trade.is_none() {
            // New trade
            let mut new_trade = Trade {
                id: 0, // Will be set by database
                pair: params.pair.clone(),
                is_open: true,
                open_rate: enter_limit_filled_price,
                open_rate_requested: Some(enter_limit_requested),
                close_rate: None,
                close_rate_requested: None,
                stake_amount,
                amount: Some(Decimal::ZERO), // Will be updated when order fills
                open_timestamp: current_time,
                close_timestamp: None,
                open_fee: Some(fee),
                close_fee: None,
                close_profit: None,
                close_profit_abs: None,
                profit_ratio: None,
                stop_loss: None,
                stop_loss_pct: None,
                initial_stop_loss: None,
                initial_stop_loss_pct: None,
                stop_loss_last_update: None,
                trailing_stop: self.strategy.trailing_stop(),
                trailing_stop_positive: self.strategy.trailing_stop_positive().map(|v| Decimal::try_from(v).unwrap_or(Decimal::ZERO)),
                trailing_stop_positive_offset: Some(Decimal::try_from(self.strategy.trailing_stop_positive_offset()).unwrap_or(Decimal::ZERO)),
                min_rate: None,
                max_rate: None,
                exit_reason: None,
                entry_tag: params.enter_tag.clone(),
                strategy: Some(self.strategy.name().to_string()),
                timeframe: Some(self.config.timeframe.clone()),
                exchange: Some(self.exchange.name().to_string()),
                interest_rate: None,
                liquidity: None,
                funding_fees: Some(funding_fees),
                open_order_id: Some(order_id.clone()),
                closing_order_id: None,
                fee_open: Some(fee),
                fee_close: Some(fee),
                fee_open_cost: Some(fee * stake_amount),
                fee_close_cost: None,
                fee_open_currency: Some(self.config.stake_currency.clone()),
                fee_close_currency: Some(self.config.stake_currency.clone()),
                nr_of_successful_entries: 0,
                nr_of_successful_exits: 0,
                canceled_exit_order_count: 0,
                is_short: params.is_short,
                trading_mode: Some(match self.config.trading_mode {
                    crate::enums::TradingMode::SPOT => "spot".to_string(),
                    crate::enums::TradingMode::MARGIN => "margin".to_string(),
                    crate::enums::TradingMode::FUTURES => "futures".to_string(),
                }),
                margin_mode: Some(match self.config.margin_mode {
                    crate::enums::MarginMode::ISOLATED => "isolated".to_string(),
                    crate::enums::MarginMode::CROSS => "cross".to_string(),
                    _ => "none".to_string(),
                }),
                liquidation_price: None,
                funding_fee: None,
                leverage,
                stoploss_on_exchange: self.strategy.stoploss_on_exchange(),
                stoploss_on_exchange_price: None,
                stoploss_on_exchange_id: None,
                realized_profit: None,
                realized_stake: None,
                orders: None,
                created_at: current_time,
                updated_at: current_time,
            };

            // Set initial stoploss
            let stoploss = self.strategy.stoploss();
            new_trade.adjust_stop_loss(new_trade.open_rate, stoploss, true);

            new_trade
        } else {
            // Existing trade (position adjustment)
            let mut existing_trade = params.trade.clone().unwrap();
            existing_trade.is_open = true;
            existing_trade.funding_fees = Some(funding_fees);
            existing_trade.open_order_id = Some(order_id.clone());
            existing_trade.updated_at = current_time;
            existing_trade
        };

        // Step 10: Save trade to database
        // Trade.session.add(trade);
        // Trade.commit();

        // Step 11: Update wallets
        let _ = self.wallets.update().await;

        // Step 12: Send notification
        self.notify_enter(&trade, &order, &order_type, pos_adjust).await;

        // Step 13: Handle position adjustment
        if pos_adjust {
            if order_status == "closed" || order_status == "filled" {
                info!("DCA order closed, trade should be up to date: {:?}", trade);
                // Cancel stoploss on exchange if needed
                self.cancel_stoploss_on_exchange(&mut trade).await;
            } else {
                info!("DCA order {}, will wait for resolution: {}", order_status, trade.pair);
            }
        }

        // Step 14: Update fees if order is non-opened
        if order_status != "open" && order_status != "new" {
            let fully_canceled = self.update_trade_state(&mut trade, &order_id, &order, current_time).await?;
            if fully_canceled && !matches!(params.mode, EntryMode::Replace) {
                // Handle fully canceled orders (IOC, etc.)
                self.handle_cancel_enter(&mut trade, &order, &order_id, "TIMEOUT").await;
            }
        }

        Ok(true)
    }

    /// Calculate trade amount with precision handling
    fn calculate_amount_with_precision(
        &self,
        stake_amount: Decimal,
        price: Decimal,
        pair: &str,
    ) -> Decimal {
        // Calculate raw amount
        let raw_amount = if price > Decimal::ZERO {
            stake_amount / price
        } else {
            return Decimal::ZERO;
        };

        // Apply precision if available
        if let Some(precision) = self.exchange.get_precision_amount(pair) {
            if precision > Decimal::ZERO {
                // Round to precision
                let precision_f64: f64 = precision.try_into().unwrap_or(8.0);
                let multiplier = 10f64.powf(precision_f64);
                let rounded = (raw_amount * Decimal::try_from(multiplier).unwrap_or(Decimal::ONE))
                    .round() / Decimal::try_from(multiplier).unwrap_or(Decimal::ONE);
                return rounded;
            }
        }

        raw_amount
    }

    /// Calculate price with precision handling
    fn calculate_price_with_precision(
        &self,
        price: Decimal,
        pair: &str,
    ) -> Decimal {
        // Apply precision if available
        if let Some(precision) = self.exchange.get_precision_price(pair) {
            if precision > Decimal::ZERO {
                let precision_f64: f64 = precision.try_into().unwrap_or(8.0);
                let multiplier = 10f64.powf(precision_f64);
                let rounded = (price * Decimal::try_from(multiplier).unwrap_or(Decimal::ONE))
                    .round() / Decimal::try_from(multiplier).unwrap_or(Decimal::ONE);
                return rounded;
            }
        }

        price
    }

    /// Get valid entry price and stake amount - mirrors FreqtradeBot.get_valid_enter_price_and_stake()
    async fn get_valid_enter_price_and_stake(
        &self,
        params: &EntryParams,
        current_time: &DateTime<Utc>,
    ) -> Result<(Decimal, Decimal, Decimal)> {
        let trade_side = if params.is_short { "short" } else { "long" };

        // Step 1: Get entry price
        let enter_limit_requested = if let Some(price) = params.price {
            price
        } else {
            self.exchange.get_rate(&params.pair, "entry", params.is_short, true).await?
        };

        // Step 2: Call custom_entry_price (not in replace mode)
        let mut final_price = enter_limit_requested;
        if !matches!(params.mode, EntryMode::Replace) {
            let custom_price = self.strategy.custom_entry_price(
                &params.pair,
                params.trade.as_ref(),
                *current_time,
                enter_limit_requested,
                params.enter_tag.as_deref(),
                trade_side,
            );
            final_price = self.get_valid_price(custom_price, enter_limit_requested);
        }

        if final_price <= Decimal::ZERO {
            return Err(ZuoyouError::PricingError("Could not determine entry price".to_string()));
        }

        // Step 3: Calculate leverage (for futures)
        let leverage = if self.config.trading_mode != crate::enums::TradingMode::SPOT && params.trade.is_none() {
            let max_leverage = self.exchange.get_max_leverage(&params.pair, params.stake_amount).await?;

            let requested_leverage = if let Some(lev) = params.leverage {
                lev
            } else {
                self.strategy.leverage(
                    &params.pair,
                    *current_time,
                    final_price,
                    Decimal::ONE,
                    trade_side,
                )
            };

            // Cap leverage between 1.0 and max_leverage
            requested_leverage.max(Decimal::ONE).min(max_leverage)
        } else {
            if let Some(ref trade) = params.trade {
                trade.leverage
            } else {
                Decimal::ONE
            }
        };

        // Step 4: Calculate min/max stake
        let min_stake_amount = self.exchange.get_min_pair_stake_amount(
            &params.pair,
            final_price,
            if !matches!(params.mode, EntryMode::PosAdjust) {
                self.strategy.stoploss()
            } else {
                0.0
            },
            leverage,
        ).await?;

        let max_stake_amount = self.exchange.get_max_pair_stake_amount(
            &params.pair,
            final_price,
            leverage,
        ).await?;

        // Step 5: Call custom_stake_amount (only for new trades)
        let mut stake_amount = params.stake_amount;
        if params.trade.is_none() {
            let stake_available = self.wallets.get_available_stake_amount();
            stake_amount = self.strategy.custom_stake_amount(
                &params.pair,
                *current_time,
                final_price,
                stake_amount,
                Some(min_stake_amount),
                max_stake_amount.min(stake_available),
                leverage,
                params.enter_tag.as_deref(),
                trade_side,
            );
        }

        // Step 6: Validate stake amount
        stake_amount = self.wallets.validate_stake_amount(
            &params.pair,
            stake_amount,
            min_stake_amount,
            max_stake_amount,
            params.trade.as_ref().map(|t| t.stake_amount),
        );

        Ok((final_price, stake_amount, leverage))
    }

    /// Get valid price - ensures price is within acceptable range
    fn get_valid_price(&self, custom_price: Decimal, proposed_price: Decimal) -> Decimal {
        // If custom_price is zero or very close to proposed_price, use proposed_price
        if custom_price == Decimal::ZERO {
            return proposed_price;
        }

        // Price validation and bounds checking
        // Custom price should not deviate more than 2% from proposed price
        if proposed_price > Decimal::ZERO {
            let max_deviation_pct = Decimal::from(2);
            let deviation_pct = ((custom_price - proposed_price).abs() / proposed_price) * Decimal::from(100);
            if deviation_pct > max_deviation_pct {
                warn!("Custom price {} deviates more than 2% from proposed price {}, using proposed", custom_price, proposed_price);
                return proposed_price;
            }
        }
        custom_price
    }

    /// Handle similar open orders - check if there's already a similar order open
    async fn handle_similar_open_order(
        &self,
        trade: &Trade,
        price: Decimal,
        amount: Decimal,
        side: &str,
    ) -> bool {
        // Check if there's already an open order for this trade
        if let Some(ref order_id) = trade.open_order_id {
            // Fetch the order and check if it's similar
            if let Ok(order) = self.exchange.fetch_order(order_id, Some(&trade.pair)).await
                && order.side == side {
                    // Check if price and amount are similar (within 1%)
                    let price_diff = if let Some(order_price) = order.price {
                        if order_price > Decimal::ZERO {
                            ((price - order_price).abs() / order_price) * Decimal::from(100)
                        } else {
                            Decimal::from(100)
                        }
                    } else {
                        Decimal::from(100)
                    };

                    let amount_diff = if order.amount > Decimal::ZERO {
                        ((amount - order.amount).abs() / order.amount) * Decimal::from(100)
                    } else {
                        Decimal::from(100)
                    };

                    if price_diff < Decimal::ONE && amount_diff < Decimal::ONE {
                        info!("Similar order already open for {} - skipping", trade.pair);
                        return true;
                    }
                }
        }
        false
    }

    /// Cancel stoploss on exchange
    async fn cancel_stoploss_on_exchange(&self, trade: &mut Trade) {
        if let Some(ref order_id) = trade.stoploss_on_exchange_id {
            info!("Cancelling stoploss order {} for trade {}", order_id, trade.id);

            if let Err(e) = self.exchange.cancel_order(order_id, Some(&trade.pair)).await {
                warn!("Failed to cancel stoploss order {}: {}", order_id, e);
            }

            trade.stoploss_on_exchange_id = None;
            trade.stoploss_on_exchange_price = None;
        }
    }

    /// Update trade state after order fill
    async fn update_trade_state(
        &self,
        trade: &mut Trade,
        order_id: &str,
        order: &ExchangeOrder,
        _current_time: DateTime<Utc>,
    ) -> Result<bool> {
        // Check if order is fully canceled
        let status = &order.status;
        if status == "canceled" || status == "cancelled" {
            let filled = order.filled.unwrap_or(Decimal::ZERO);
            if filled == Decimal::ZERO {
                // Fully canceled
                trade.open_order_id = None;
                trade.is_open = false;
                trade.exit_reason = Some("fully_canceled".to_string());
                return Ok(true);
            }
        }

        // Update trade if order is filled
        if status == "closed" || status == "filled" {
            let fill_price = order.average.unwrap_or(order.price.unwrap_or(trade.open_rate));
            let fill_amount = order.filled.unwrap_or(order.amount);

            if trade.open_order_id.as_deref() == Some(order_id) {
                // Entry order filled
                trade.open_rate = fill_price;
                trade.amount = Some(fill_amount);
                trade.open_order_id = None;
                trade.nr_of_successful_entries += 1;
            }
        }

        Ok(false)
    }

    /// Handle cancel entry - handle canceled entry orders
    async fn handle_cancel_enter(
        &self,
        trade: &mut Trade,
        order: &ExchangeOrder,
        order_id: &str,
        reason: &str,
    ) {
        warn!("Entry order {} canceled - reason: {}", order_id, reason);

        let filled = order.filled.unwrap_or(Decimal::ZERO);
        if filled > Decimal::ZERO {
            // Partially filled - keep the trade
            info!("Entry partially filled: {} - keeping trade", filled);
            trade.amount = Some(filled);
            trade.open_order_id = None;
            trade.nr_of_successful_entries += 1;
        } else {
            // Fully unfilled - remove trade
            info!("Entry fully unfilled - removing trade");
            trade.is_open = false;
            trade.open_order_id = None;
            trade.exit_reason = Some(reason.to_string());
        }
    }

    /// Send entry notification
    async fn notify_enter(&self, trade: &Trade, order: &ExchangeOrder, _order_type: &str, _sub_trade: bool) {
        info!(
            "ENTER NOTIFICATION: {} {} {}@{} - trade_id: {}",
            if trade.is_short { "SHORT" } else { "LONG" },
            trade.pair,
            order.amount,
            order.price.unwrap_or(Decimal::ZERO),
            trade.id
        );
    }

    /// Execute trade exit - mirrors FreqtradeBot.execute_trade_exit()
    pub async fn execute_trade_exit(&self, params: &ExitParams) -> Result<bool> {
        let mut trade = params.trade.clone();
        let current_time = Utc::now();

        info!("Executing exit for trade {} - pair: {} - reason: {}",
              trade.id, trade.pair, params.exit_reason);

        // Step 1: Check if trade is open
        if !trade.is_open {
            warn!("Trade {} is not open", trade.id);
            return Ok(false);
        }

        // Step 2: Get exit rate
        let exit_limit = if let Some(limit) = params.limit {
            limit
        } else {
            // Fetch current market price
            let ticker = self.exchange.fetch_ticker(&trade.pair).await?;
            ticker.last.unwrap_or(trade.open_rate)
        };

        if exit_limit <= Decimal::ZERO {
            warn!("Invalid exit price for trade {}", trade.id);
            return Ok(false);
        }

        // Step 3: Calculate exit amount (support partial exit)
        let exit_amount = if let Some(sub_trade_amt) = params.sub_trade_amt {
            // Partial exit - use specified amount
            if sub_trade_amt <= Decimal::ZERO || sub_trade_amt > trade.amount.unwrap_or(Decimal::ZERO) {
                warn!("Invalid sub_trade_amt: {}", sub_trade_amt);
                return Ok(false);
            }
            sub_trade_amt
        } else {
            // Full exit - use entire position
            trade.amount.unwrap_or(Decimal::ZERO)
        };

        // Step 4: Apply precision
        let exit_amount = self.calculate_amount_with_precision(
            exit_amount * exit_limit,
            exit_limit,
            &trade.pair,
        );
        let exit_price = self.calculate_price_with_precision(exit_limit, &trade.pair);

        // Step 5: Get order type
        let order_type = params.ordertype.clone()
            .unwrap_or_else(|| self.strategy.order_types_exit());
        let time_in_force = self.strategy.order_time_in_force_exit();

        // Step 6: Confirm trade exit
        let side = if trade.is_short { "buy" } else { "sell" };
        if !self.strategy.confirm_trade_exit(
            &trade.pair,
            &trade,
            &order_type,
            exit_amount,
            exit_price,
            &time_in_force,
            &params.exit_reason,
            current_time,
        ) {
            info!("User denied exit for trade {}", trade.id);
            return Ok(false);
        }

        // Step 7: Create exit order
        let order_params: HashMap<String, serde_json::Value> = HashMap::new();

        let order = self.exchange.create_order(
            &trade.pair,
            &order_type,
            side,
            exit_amount,
            Some(exit_price),
            Some(order_params),
            Some(trade.leverage),
            false,
        ).await?;

        let order_id = order.id.clone();
        let order_status = order.status.clone();

        info!("Exit order {} created for {} - status: {}", order_id, trade.pair, order_status);

        // Step 8: Update trade
        trade.close_rate_requested = Some(exit_price);
        trade.closing_order_id = Some(order_id.clone());

        // Step 9: Handle order status
        match order_status.as_str() {
            "expired" | "rejected" => {
                warn!("Exit order {} expired or rejected", order_id);
                trade.closing_order_id = None;
                return Ok(false);
            }
            "closed" | "filled" => {
                info!("Exit order {} filled", order_id);
                // Update trade state
                trade.close_rate = Some(exit_price);
                trade.close_timestamp = Some(current_time);
                trade.is_open = false;
                trade.exit_reason = Some(params.exit_reason.clone());

                if let Some(filled_amount) = order.filled {
                    trade.amount = Some(filled_amount);
                }

                // For partial exit, keep trade open with reduced amount
                if let Some(sub_trade_amt) = params.sub_trade_amt {
                    let remaining = trade.amount.unwrap_or(Decimal::ZERO) - sub_trade_amt;
                    if remaining > Decimal::ZERO {
                        trade.is_open = true;
                        trade.amount = Some(remaining);
                        trade.closing_order_id = None;
                        info!("Partial exit - remaining amount: {}", remaining);
                    }
                }
            }
            _ => {
                info!("Exit order {} still open", order_id);
                trade.close_rate_requested = Some(exit_price);
                trade.closing_order_id = Some(order_id);
            }
        }

        // Step 10: Send notification
        self.notify_exit(&trade, &order, &order_type, params.sub_trade_amt.is_some()).await;

        Ok(true)
    }

    /// Send exit notification
    async fn notify_exit(&self, trade: &Trade, order: &ExchangeOrder, _order_type: &str, is_partial: bool) {
        let profit = trade.calc_profit(order.price.unwrap_or(Decimal::ZERO));
        info!(
            "EXIT NOTIFICATION: {} {} {}@{} - trade_id: {} - partial: {} - profit: {}",
            if trade.is_short { "SHORT" } else { "LONG" },
            trade.pair,
            order.amount,
            order.price.unwrap_or(Decimal::ZERO),
            trade.id,
            is_partial,
            profit
        );
    }

    /// Create stoploss order on exchange
    /// Mirrors FreqtradeBot._execute_sell() stoploss on exchange logic
    pub async fn create_stoploss_on_exchange(&self, trade: &mut Trade) -> Result<bool> {
        if !trade.stoploss_on_exchange {
            return Ok(false);
        }

        let stoploss_price = match trade.stop_loss {
            Some(sl) => sl,
            None => {
                warn!("No stoploss price set for trade {}", trade.id);
                return Ok(false);
            }
        };

        info!("Creating stoploss order on exchange for trade {} @ {}", trade.id, stoploss_price);

        // Determine side (opposite of entry)
        let side = if trade.is_short { "buy" } else { "sell" };

        // Get amount
        let amount = trade.amount.unwrap_or(Decimal::ZERO);
        if amount <= Decimal::ZERO {
            warn!("Invalid amount for stoploss order");
            return Ok(false);
        }

        // Create stoploss order
        let stoploss_order_type = "stop_loss_limit";

        match self.exchange.create_order(
            &trade.pair,
            stoploss_order_type,
            side,
            amount,
            Some(stoploss_price),
            None,
            Some(trade.leverage),
            false,
        ).await {
            Ok(order) => {
                info!("Stoploss order created: {} @ {}", order.id, stoploss_price);
                trade.stoploss_on_exchange_id = Some(order.id.clone());
                trade.stoploss_on_exchange_price = Some(stoploss_price);
                Ok(true)
            }
            Err(e) => {
                error!("Failed to create stoploss order: {}", e);
                trade.stoploss_on_exchange_id = None;
                trade.stoploss_on_exchange_price = None;
                Err(crate::errors::ZuoyouError::Exchange(
                    format!("Failed to create stoploss order: {}", e)
                ))
            }
        }
    }

    /// Check if stoploss order on exchange was triggered
    pub async fn check_stoploss_on_exchange(&self, trade: &mut Trade) -> Result<bool> {
        if let Some(ref order_id) = trade.stoploss_on_exchange_id {
            match self.exchange.fetch_order(order_id, Some(&trade.pair)).await {
                Ok(order) => {
                    if order.status == "closed" || order.status == "filled" {
                        info!("Stoploss order {} triggered for trade {}", order_id, trade.id);
                        // Stoploss was triggered
                        // Update trade state
                        trade.close_rate = Some(order.price.unwrap_or(trade.stop_loss.unwrap_or(Decimal::ZERO)));
                        trade.close_timestamp = Some(Utc::now());
                        trade.closing_order_id = Some(order_id.clone());
                        trade.exit_reason = Some("stop_loss".to_string());
                        trade.is_open = false;
                        return Ok(true);
                    }
                }
                Err(e) => {
                    warn!("Failed to fetch stoploss order {}: {}", order_id, e);
                }
            }
        }

        Ok(false)
    }
}
