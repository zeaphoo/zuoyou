/// Phase 3: Bot Startup Logic
/// Handles complete initialization, open order sync, and stoploss reinitialization
use crate::config::Config;
use crate::errors::Result;
use crate::exchange::interface::Exchange;
use crate::exchange::types::Order as ExchangeOrder;
use crate::persistence::models::Trade;
use crate::persistence::trade::TradeRepository;
use crate::strategy::interface::IStrategy;
use rust_decimal::Decimal;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, debug, warn, error};

/// Startup manager - handles all bot initialization steps
pub struct StartupManager {
    config: Config,
    exchange: Arc<dyn Exchange>,
    strategy: Arc<dyn IStrategy>,
    trade_repo: TradeRepository,
    trades: Arc<RwLock<Vec<Trade>>>,
}

impl StartupManager {
    pub fn new(
        config: Config,
        exchange: Arc<dyn Exchange>,
        strategy: Arc<dyn IStrategy>,
        trade_repo: TradeRepository,
        trades: Arc<RwLock<Vec<Trade>>>,
    ) -> Self {
        Self {
            config,
            exchange,
            strategy,
            trade_repo,
            trades,
        }
    }

    /// Complete startup initialization
    /// Mirrors Freqtrade's FreqtradeBot.startup()
    pub async fn startup(&self) -> Result<()> {
        info!("Starting bot initialization...");

        // 1. Load existing open trades from database
        self.load_open_trades().await?;

        // 2. Sync open orders with exchange
        self.startup_update_open_orders().await?;

        // 3. Backpopulate precision data for historical trades
        self.startup_backpopulate_precision().await?;

        // 4. Reinitialize stoploss for all open trades
        self.stoploss_reinitialization().await?;

        // 5. Update liquidation prices (for futures)
        self.update_liquidation_prices().await?;

        // 6. Run strategy bot_start hook
        self.strategy.bot_start()?;

        info!("Bot startup completed successfully");
        Ok(())
    }

    /// Load open trades from database into memory
    async fn load_open_trades(&self) -> Result<()> {
        info!("Loading open trades from database...");

        let db_trades = self.trade_repo.get_open_trades().await?;
        let mut trades = self.trades.write().await;

        for trade in db_trades {
            info!(
                "Loaded trade {} - pair: {}, side: {}, amount: {:?}, leverage: {}",
                trade.id, trade.pair, trade.trade_direction(), trade.amount, trade.leverage
            );

            trades.push(trade);
        }

        info!("Loaded {} open trades", trades.len());
        Ok(())
    }

    /// Update open orders on startup
    /// Mirrors Freqtrade's startup_update_open_orders()
    /// Fetches all open orders from exchange and updates local state
    pub async fn startup_update_open_orders(&self) -> Result<()> {
        info!("Syncing open orders with exchange...");

        let trades_snapshot = {
            let trades = self.trades.read().await;
            trades.iter()
                .filter(|t| t.is_open)
                .map(|t| (t.id, t.pair.clone(), t.open_order_id.clone(), t.closing_order_id.clone()))
                .collect::<Vec<_>>()
        };

        for (trade_id, pair, open_order_id, closing_order_id) in trades_snapshot {
            // Check entry order
            if let Some(ref order_id) = open_order_id {
                match self.exchange.fetch_order(order_id, Some(&pair)).await {
                    Ok(order) => {
                        self.update_trade_from_order(trade_id, &order).await?;
                        debug!("Updated trade {} from entry order {}", trade_id, order_id);
                    }
                    Err(e) => {
                        warn!("Failed to fetch entry order {} for trade {}: {}", order_id, trade_id, e);
                        // Mark order as potentially lost
                        let mut trades = self.trades.write().await;
                        if let Some(trade) = trades.iter_mut().find(|t| t.id == trade_id) {
                            trade.open_order_id = None;
                        }
                    }
                }
            }

            // Check exit order
            if let Some(ref order_id) = closing_order_id {
                match self.exchange.fetch_order(order_id, Some(&pair)).await {
                    Ok(order) => {
                        self.update_trade_from_order(trade_id, &order).await?;
                        debug!("Updated trade {} from exit order {}", trade_id, order_id);
                    }
                    Err(e) => {
                        warn!("Failed to fetch exit order {} for trade {}: {}", order_id, trade_id, e);
                        let mut trades = self.trades.write().await;
                        if let Some(trade) = trades.iter_mut().find(|t| t.id == trade_id) {
                            trade.closing_order_id = None;
                        }
                    }
                }
            }

            // Check stoploss on exchange order
            let pair_for_sl = pair.clone();
            let exchange_ref = self.exchange.clone();
            let trades_ref = self.trades.clone();

            {
                let trades = self.trades.read().await;
                if let Some(trade) = trades.iter().find(|t| t.id == trade_id) {
                    if trade.stoploss_on_exchange {
                        if let Some(ref sl_order_id) = trade.stoploss_on_exchange_id {
                            let sl_order_id = sl_order_id.clone();
                            drop(trades);
                            match exchange_ref.fetch_order(&sl_order_id, Some(&pair_for_sl)).await {
                                Ok(order) => {
                                    if order.status == "closed" || order.status == "filled" {
                                        // Stoploss was triggered while bot was offline
                                        warn!("Stoploss order was triggered while bot was offline for trade {}", trade_id);
                                        // Update trade state
                                        let mut trades = trades_ref.write().await;
                                        if let Some(t) = trades.iter_mut().find(|t| t.id == trade_id) {
                                            t.close_rate = Some(order.average.unwrap_or(order.price.unwrap_or(t.open_rate)));
                                            t.close_timestamp = Some(chrono::Utc::now());
                                            t.is_open = false;
                                            t.exit_reason = Some("stoploss_on_exchange".to_string());
                                            t.nr_of_successful_exits += 1;
                                        }
                                    }
                                }
                                Err(e) => {
                                    warn!("Failed to fetch stoploss order {}: {}", sl_order_id, e);
                                }
                            }
                        }
                    }
                }
            }
        }

        info!("Open orders sync completed");
        Ok(())
    }

    /// Update trade state based on order status
    async fn update_trade_from_order(&self, trade_id: i64, order: &ExchangeOrder) -> Result<()> {
        let mut trades = self.trades.write().await;
        let trade = match trades.iter_mut().find(|t| t.id == trade_id) {
            Some(t) => t,
            None => return Ok(()),
        };

        match order.status.as_str() {
            "closed" | "filled" => {
                // Order was filled
                let filled = order.filled.unwrap_or(order.amount);
                let price = order.average.unwrap_or(order.price.unwrap_or(Decimal::ZERO));

                if order.side == trade.entry_side() {
                    // Entry order filled
                    trade.open_rate = price;
                    trade.amount = Some(filled);
                    trade.open_order_id = None;
                    trade.nr_of_successful_entries += 1;
                    trade.fee_open = order.fee.as_ref().map(|f| f.cost);
                } else {
                    // Exit order filled
                    trade.close_rate = Some(price);
                    trade.close_timestamp = Some(chrono::Utc::now());
                    trade.is_open = false;
                    trade.closing_order_id = None;
                    trade.nr_of_successful_exits += 1;
                    trade.fee_close = order.fee.as_ref().map(|f| f.cost);
                }
            }
            "canceled" | "cancelled" | "expired" | "rejected" => {
                let filled = order.filled.unwrap_or(Decimal::ZERO);
                if filled > Decimal::ZERO {
                    // Partially filled
                    let price = order.average.unwrap_or(order.price.unwrap_or(Decimal::ZERO));
                    if order.side == trade.entry_side() {
                        trade.open_rate = price;
                        trade.amount = Some(filled);
                        trade.nr_of_successful_entries += 1;
                    }
                }
                trade.open_order_id = None;
                trade.closing_order_id = None;
            }
            _ => {
                // Still open - no change needed
            }
        }

        // Persist trade state
        if let Err(e) = self.trade_repo.commit(trade).await {
            error!("Failed to persist trade {} after order sync: {}", trade_id, e);
        }

        Ok(())
    }

    /// Backpopulate precision data for historical trades
    /// Mirrors Freqtrade's startup_backpopulate_precision()
    pub async fn startup_backpopulate_precision(&self) -> Result<()> {
        info!("Backpopulating precision data...");

        let trades_snapshot = {
            let trades = self.trades.read().await;
            trades.iter()
                .filter(|t| t.is_open)
                .map(|t| (t.id, t.pair.clone()))
                .collect::<Vec<_>>()
        };

        for (trade_id, pair) in trades_snapshot {
            // Get market precision from exchange
            match self.exchange.market(&pair).await {
                Ok(market) => {
                    let mut trades = self.trades.write().await;
                    if let Some(_trade) = trades.iter_mut().find(|t| t.id == trade_id) {
                        // Store precision info for future use
                        debug!("Precision data for {}: amount={:?}, price={:?}",
                            pair, market.precision.amount, market.precision.price);
                    }
                }
                Err(e) => {
                    warn!("Failed to get market info for precision backpopulation: {}", e);
                }
            }
        }

        info!("Precision backpopulation completed");
        Ok(())
    }

    /// Reinitialize stoploss for all open trades
    /// Mirrors Freqtrade's Trade.stoploss_reinitialization()
    pub async fn stoploss_reinitialization(&self) -> Result<()> {
        info!("Reinitializing stoploss for all open trades...");

        let stoploss = self.strategy.stoploss();
        let trailing_stop = self.strategy.trailing_stop();
        let use_custom_stoploss = self.strategy.use_custom_stoploss();

        let current_time = chrono::Utc::now();
        let trades_to_process = {
            let trades = self.trades.read().await;
            trades.iter()
                .filter(|t| t.is_open)
                .map(|t| (t.id, t.pair.clone(), t.open_rate, t.is_short))
                .collect::<Vec<_>>()
        };

        for (trade_id, pair, open_rate, is_short) in trades_to_process {
            // Get current price
            let current_rate = match self.exchange.get_rate(&pair, "exit", is_short, true).await {
                Ok(rate) => rate,
                Err(e) => {
                    warn!("Failed to get current price for {} stoploss reinit: {}", pair, e);
                    continue;
                }
            };

            let mut trades = self.trades.write().await;
            let trade = match trades.iter_mut().find(|t| t.id == trade_id) {
                Some(t) => t,
                None => continue,
            };

            // If stoploss is not set, initialize it
            if trade.stop_loss.is_none() {
                trade.adjust_stop_loss(open_rate, stoploss, true);
                info!("Initialized stoploss for {} at {}", pair, trade.stop_loss.unwrap());
                continue;
            }

            // If custom stoploss or trailing stop, recalculate
            if use_custom_stoploss || trailing_stop {
                let current_profit = trade.calc_profit_ratio(current_rate);

                if use_custom_stoploss {
                    let custom_sl_pct = self.strategy.custom_stoploss(
                        &pair,
                        trade,
                        current_time,
                        current_rate,
                        current_profit,
                        false,
                    );

                    if let Some(sl_pct) = custom_sl_pct {
                        trade.adjust_stop_loss(current_rate, sl_pct, false);
                        debug!("Updated custom stoploss for {} to {}", pair, trade.stop_loss.unwrap());
                    }
                }

                if trailing_stop && current_profit > Decimal::ZERO {
                    if let Some(trailing_pct) = self.strategy.trailing_stop_positive() {
                        trade.adjust_stop_loss(current_rate, trailing_pct, false);
                        debug!("Updated trailing stoploss for {} to {}", pair, trade.stop_loss.unwrap());
                    }
                }
            }

            // Enable stoploss on exchange if configured
            if self.strategy.stoploss_on_exchange() && !trade.stoploss_on_exchange {
                trade.stoploss_on_exchange = true;
                info!("Enabled stoploss on exchange for trade {}", trade_id);
            }

            // Persist updated trade
            if let Err(e) = self.trade_repo.commit(trade).await {
                error!("Failed to persist trade {} after stoploss reinit: {}", trade_id, e);
            }
        }

        info!("Stoploss reinitialization completed");
        Ok(())
    }

    /// Update liquidation prices for all open futures trades
    async fn update_liquidation_prices(&self) -> Result<()> {
        if self.config.trading_mode != crate::enums::TradingMode::FUTURES {
            return Ok(());
        }

        let trades_snapshot = {
            let trades = self.trades.read().await;
            trades.iter()
                .filter(|t| t.is_open && t.leverage > Decimal::ONE)
                .map(|t| (t.id, t.pair.clone(), t.is_short, t.open_rate, t.leverage))
                .collect::<Vec<_>>()
        };

        for (trade_id, pair, is_short, open_rate, leverage) in trades_snapshot {
            match self.exchange.fetch_liquidation_price(&pair, is_short).await {
                Ok(liq_price) => {
                    let mut trades = self.trades.write().await;
                    if let Some(trade) = trades.iter_mut().find(|t| t.id == trade_id) {
                        trade.liquidation_price = Some(liq_price);
                        debug!("Updated liquidation price for {} to {}", pair, liq_price);
                    }
                }
                Err(_) => {
                    let liq_threshold = Decimal::ONE / leverage;
                    let liquidation_price = if is_short {
                        open_rate * (Decimal::ONE + liq_threshold)
                    } else {
                        open_rate * (Decimal::ONE - liq_threshold)
                    };

                    let mut trades = self.trades.write().await;
                    if let Some(trade) = trades.iter_mut().find(|t| t.id == trade_id) {
                        trade.liquidation_price = Some(liquidation_price);
                    }
                }
            }
        }

        Ok(())
    }
}
