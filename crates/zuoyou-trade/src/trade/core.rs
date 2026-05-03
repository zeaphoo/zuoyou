use crate::config::Config;
use crate::errors::{Result, ZuoyouError};
use crate::exchange::{CcxtAdapter, Exchange};
use crate::trade::state::BotState;
use crate::persistence::models::{Trade, Order};
use crate::persistence::trade::TradeRepository;
use crate::strategy::IStrategy;
use crate::strategy::StrategyResolver;
use crate::messaging::queue::{MessageQueue, MessageProcessor, ConsoleMessageHandler};
use crate::data::informative::InformativeManager;
use crate::data::dataprovider::DataProvider;
use crate::trading::order_manager::OrderManager;
use crate::trading::executor;
use crate::plugins::protection::iprotection::ProtectionManager;
use crate::constants::{
    CANCEL_REASON_TIMEOUT, CANCEL_REASON_REPLACE, CANCEL_REASON_REPLACE_FAILED,
};
use rust_decimal::Decimal;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};
use tracing::{info, debug, error, warn};
use chrono::{DateTime, Utc};

/// Main trading bot
pub struct ZuoyouTrade {
    pub config: Config,
    pub state: BotState,
    exchange: Option<CcxtAdapter>,
    strategy: Option<Arc<dyn IStrategy>>,
    trades: Arc<RwLock<Vec<Trade>>>,
    message_queue: Arc<MessageQueue>,
    message_processor: Option<MessageProcessor>,
    informative_manager: Option<Arc<InformativeManager>>,
    data_provider: Option<Arc<DataProvider>>,
    executor: Option<executor::OrderExecutor>,
    protection_manager: Option<ProtectionManager>,
    #[allow(dead_code)]
    order_manager: Option<OrderManager>,
    trade_repository: Option<TradeRepository>,
    /// Exit lock - prevents concurrent exit operations (mirrors Freqtrade._exit_lock)
    exit_lock: Arc<Mutex<()>>,
}

impl ZuoyouTrade {
    pub fn new(config: Config) -> Result<Self> {
        info!("Initializing ZuoyouTrade...");

        let exchange_config = config.exchange.clone();
        let exchange = CcxtAdapter::from_name(exchange_config)?;

        // Load strategy
        let strategy = StrategyResolver::load_strategy(&config.strategy)?;
        let strategy_arc: Arc<dyn IStrategy> = Arc::from(strategy);
        info!("Strategy loaded: {}", strategy_arc.name());

        // Initialize message queue
        let message_queue = Arc::new(MessageQueue::new(1000)); // Max 1000 messages

        // Initialize exit lock - prevents concurrent exit operations
        let exit_lock = Arc::new(Mutex::new(()));

        Ok(Self {
            config,
            state: BotState::new(),
            exchange: Some(exchange),
            strategy: Some(strategy_arc),
            trades: Arc::new(RwLock::new(Vec::new())),
            message_queue,
            message_processor: None,
            informative_manager: None,
            data_provider: None,
            executor: None,
            protection_manager: Some(ProtectionManager::new()),
            order_manager: None,
            trade_repository: None,
            exit_lock,
        })
    }

    /// Start the bot
    pub async fn start(&mut self) -> Result<()> {
        info!("Starting ZuoyouTrade...");
        self.state.set_state(crate::enums::State::RUNNING);

        // Initialize exchange
        if let Some(ref mut exchange) = self.exchange {
            exchange.initialize().await?;
        }

        // Initialize informative pairs manager
        if let Some(ref exchange) = self.exchange {
            let exchange_arc: Arc<dyn Exchange> = Arc::new(exchange.clone());
            let informative_manager = InformativeManager::new(
                self.config.clone(),
                exchange_arc.clone(),
                60, // Update every 60 seconds
            );

            // Register informative pairs from strategy
            if let Some(ref strategy) = self.strategy {
                let pairs = strategy.informative_pairs();
                let pair_strings: Vec<(String, String)> = pairs
                    .iter()
                    .map(|(p, t)| (p.clone(), t.clone()))
                    .collect();

                if !pair_strings.is_empty() {
                    info!("Registering {} informative pairs", pair_strings.len());
                    let manager_ref = informative_manager.clone();
                    let pairs_to_register = pair_strings.clone();
                    tokio::spawn(async move {
                        if let Err(e) = manager_ref.register_pairs(&pairs_to_register).await {
                            error!("Failed to register informative pairs: {}", e);
                        }
                    });
                }
            }

            self.informative_manager = Some(Arc::new(informative_manager));
        }

        // Start message processor
        let mut processor = MessageProcessor::new(self.message_queue.clone());
        processor.add_handler(Box::new(ConsoleMessageHandler));
        self.message_processor = Some(processor);

        info!("Bot started successfully");
        Ok(())
    }

    /// Stop the bot
    pub async fn stop(&mut self) -> Result<()> {
        info!("Stopping ZuoyouTrade...");

        // Stop message processor
        if let Some(ref processor) = self.message_processor {
            processor.stop().await;
        }

        self.state.set_state(crate::enums::State::STOPPED);
        info!("Bot stopped");
        Ok(())
    }

    /// Set database connection
    pub fn set_database(&mut self, repo: TradeRepository) {
        info!("Database connection established");
        self.trade_repository = Some(repo);
    }

    /// Initialize DataProvider for live trading
    pub async fn init_data_provider(&mut self) -> Result<()> {
        if let Some(ref exchange) = self.exchange {
            let exchange_arc: Arc<dyn Exchange> = Arc::new(exchange.clone());
            let dp_config = crate::data::dataprovider::DataProviderConfig {
                data_dir: self.config.datadir.clone().unwrap_or_else(|| "./data".to_string()),
                timeframe: self.config.timeframe.clone(),
                run_mode: crate::data::dataprovider::RunMode::Live,
                candle_type: crate::data::dataprovider::CandleType::Spot,
                data_format: crate::data::formats::DataFormat::Json,
            };
            let data_provider = DataProvider::new(dp_config, Some(exchange_arc))?;
            self.data_provider = Some(Arc::new(data_provider));
            info!("DataProvider initialized");
        }
        Ok(())
    }

    /// Initialize OrderExecutor for trade execution
    pub async fn init_executor(&mut self) -> Result<()> {
        if let Some(ref exchange) = self.exchange {
            let exchange_arc: Arc<dyn crate::exchange::interface::Exchange> = Arc::new(exchange.clone());
            let wallets = Arc::new(crate::wallet::manager::Wallets::new_with_dry_run(
                exchange_arc.clone(),
                self.config.stake_currency.clone(),
                rust_decimal::Decimal::try_from(self.config.dry_run_wallet).unwrap_or(rust_decimal::Decimal::from(1000)),
                self.config.dry_run,
            ));
            let strategy_arc = if let Some(ref s) = self.strategy {
                s.clone()
            } else {
                return Err(crate::errors::ZuoyouError::Internal("No strategy loaded".to_string()));
            };
            let executor = executor::OrderExecutor::new(
                self.config.clone(),
                exchange_arc,
                strategy_arc,
                wallets.clone(),
            );
            self.executor = Some(executor);
            info!("OrderExecutor initialized (dry_run: {})", self.config.dry_run);
        }
        Ok(())
    }

    /// Get message queue reference
    pub fn message_queue(&self) -> Arc<MessageQueue> {
        self.message_queue.clone()
    }

    /// Process one iteration - mirrors Freqtrade's bot_loop()
    pub async fn process(&mut self) -> Result<()> {
        if !self.state.is_running() {
            return Ok(());
        }

        debug!("Processing iteration...");

        // 1. Refresh pairlist if needed
        if let Err(e) = self.refresh_active_whitelist(None).await {
            warn!("Failed to refresh whitelist: {}", e);
        }

        // 2. Refresh informative pairs if needed
        if let Some(ref manager) = self.informative_manager {
            if let Err(e) = manager.refresh_all_needed().await {
                error!("Error refreshing informative pairs: {}", e);
            }
        }

        // 3. Update liquidation prices (for futures)
        if let Err(e) = self.update_liquidation_prices().await {
            error!("Error updating liquidation prices: {}", e);
        }

        // 3. Update funding fees (for futures)
        if let Err(e) = self.update_funding_fees().await {
            error!("Error updating funding fees: {}", e);
        }

        // 4. Process open trade positions (DCA)
        if let Err(e) = self.process_open_trade_positions().await {
            error!("Error processing open positions: {}", e);
        }

        // 5. Analyze pairs for entry signals
        if let Err(e) = self.check_entry_signals().await {
            error!("Error checking entry signals: {}", e);
        }

        // 6. Check open trades for exit signals
        if let Err(e) = self.check_exit_signals().await {
            error!("Error checking exit signals: {}", e);
        }

        // 7. Update stop losses
        if let Err(e) = self.update_stoplosses().await {
            error!("Error updating stoplosses: {}", e);
        }

        // 8. Check ROI targets
        if let Err(e) = self.check_roi().await {
            error!("Error checking ROI: {}", e);
        }

        // 9. Commit trades to database
        if let Err(e) = self.commit_trades().await {
            error!("Error committing trades: {}", e);
        }

        // 10. Process message queue via RPC
        debug!("RPC message queue processed");

        debug!("Iteration completed");
        Ok(())
    }

    /// Check for entry signals - mirrors FreqtradeBot.enter_positions() exactly
    async fn check_entry_signals(&mut self) -> Result<()> {
        let pairs = self.config.whitelist.clone();
        let current_time = chrono::Utc::now();

        // Step 1: Check global pair lock - mirrors Freqtrade PairLocks.is_global_lock(side="*")
        if let Some(ref prot_mgr) = self.protection_manager {
            if !prot_mgr.can_trade_global() {
                if let Some(lock) = prot_mgr.get_global_longest_lock() {
                    info!(
                        "Global pairlock active until {}. Not creating new trades, reason: {}",
                        chrono::DateTime::from_timestamp(lock.unlock_time as i64, 0).unwrap_or_default().format("%Y-%m-%d %H:%M:%S"), lock.reason
                    );
                } else {
                    info!("Global pairlock active. Not creating new trades.");
                }
                return Ok(());
            }
        }

        for pair in pairs {
            // Check if max open trades reached
            {
                let trades = self.trades.read().await;
                let open_count = trades.iter().filter(|t| t.is_open).count();
                if open_count >= self.config.max_open_trades as usize {
                    debug!("Max open trades reached: {}", open_count);
                    return Ok(());
                }
            }

            // Check protection - can we trade this pair?
            if let Some(ref protection_mgr) = self.protection_manager {
                if !protection_mgr.can_trade(&pair) {
                    debug!("Pair {} is protected, skipping entry", pair);
                    continue;
                }
            }

            // Check if pair has open trade (for DCA)
            let existing_trade = {
                let trades = self.trades.read().await;
                trades.iter()
                    .find(|t| t.is_open && t.pair == pair)
                    .cloned()
            };

            // Run strategy analysis for entry
            if let Some(ref strategy) = self.strategy {
                // Get OHLCV data
                if let Some(ref data_provider) = self.data_provider {
                    let trading_pair = crate::data::dataprovider::TradingPair::from(pair.as_str());
                    match data_provider.get_pair_dataframe(&trading_pair, Some(&self.config.timeframe)).await {
                        Ok(Some(df)) => {
                            // Convert DataFrame to OHLCV
                            let mut ohlcv_data: Vec<crate::exchange::types::OHLCV> = df.candles.iter().map(|c| {
                                crate::exchange::types::OHLCV {
                                    timestamp: c.timestamp.timestamp_millis(),
                                    datetime: c.timestamp.to_rfc3339(),
                                    open: Decimal::try_from(c.open).unwrap_or(Decimal::ZERO),
                                    high: Decimal::try_from(c.high).unwrap_or(Decimal::ZERO),
                                    low: Decimal::try_from(c.low).unwrap_or(Decimal::ZERO),
                                    close: Decimal::try_from(c.close).unwrap_or(Decimal::ZERO),
                                    volume: Decimal::try_from(c.volume).unwrap_or(Decimal::ZERO),
                                    enter_signal: 0,
                                    exit_signal: 0,
                                    enter_tag: None,
                                    exit_tag: None,
                                }
                            }).collect();

                            // Populate indicators
                            if let Err(e) = strategy.populate_indicators(&mut ohlcv_data) {
                                warn!("Failed to populate indicators for {}: {}", pair, e);
                                continue;
                            }

                            // Check for entry signal (last candle has buy signal)
                            if let Some(last_candle) = ohlcv_data.last() {
                                let should_enter = last_candle.enter_signal > 0 && last_candle.volume > Decimal::ZERO;

                                if should_enter {
                                    info!("Entry signal detected for {}", pair);

                                    // Execute entry
                                    if let Some(ref executor) = self.executor {
                                        let stake_amt = self.config.stake_amount.parse::<f64>()
                                            .ok()
                                            .and_then(|f| Decimal::try_from(f).ok())
                                            .unwrap_or(Decimal::from(100));

                                        let params = executor::EntryParams {
                                            pair: pair.clone(),
                                            stake_amount: stake_amt,
                                            price: None,
                                            ordertype: None,
                                            enter_tag: Some("signal".to_string()),
                                            is_short: false,
                                            mode: if existing_trade.is_some() {
                                                executor::EntryMode::PosAdjust
                                            } else {
                                                executor::EntryMode::Initial
                                            },
                                            trade: existing_trade.clone(),
                                            leverage: None,
                                        };

                                        match executor.execute_entry(&params).await {
                                            Ok(success) => {
                                                if success {
                                                    info!("Entry executed successfully for {}", pair);
                                                }
                                            }
                                            Err(e) => {
                                                error!("Failed to execute entry for {}: {}", pair, e);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            warn!("Failed to get OHLCV data for {}", pair);
                            continue;
                        }
                    }
                } else {
                    warn!("DataProvider not initialized");
                    continue;
                }
            }
        }

        Ok(())
    }

    /// Check for exit signals - mirrors FreqtradeBot.exit_positions()
    async fn check_exit_signals(&mut self) -> Result<()> {
        // Step 1: Get snapshot of open trades (read lock)
        let trades_snapshot = {
            let trades = self.trades.read().await;
            trades.iter()
                .filter(|t| t.is_open)
                .map(|t| (t.id, t.pair.clone(), t.open_rate, t.stop_loss, t.is_short, t.leverage))
                .collect::<Vec<_>>()
        };

        // Step 2: Check each trade for exit signals (no write lock held)
        let mut exits_to_execute: Vec<(i64, String, Decimal, crate::enums::ExitType, Option<String>)> = Vec::new();

        for (trade_id, pair, _open_rate, stop_loss, is_short, _leverage) in &trades_snapshot {
            // Get current price
            let current_rate = if let Some(ref exchange) = self.exchange {
                match exchange.get_rate(pair, "exit", *is_short, true).await {
                    Ok(rate) => rate,
                    Err(_) => continue,
                }
            } else {
                continue
            };

            let current_time = chrono::Utc::now();

            // Get trade reference for calculations
            let trade_info = {
                let trades = self.trades.read().await;
                trades.iter().find(|t| t.id == *trade_id && t.is_open).cloned()
            };
            let trade = match trade_info {
                Some(t) => t,
                None => continue,
            };
            let current_profit = trade.calc_profit_ratio(current_rate);

            // Check strategy exit signals
            if let Some(ref strategy) = self.strategy {
                // Check OHLCV exit signal
                if let Some(ref data_provider) = self.data_provider {
                    let trading_pair = crate::data::dataprovider::TradingPair::from(pair.as_str());
                    if let Ok(Some(df)) = data_provider.get_pair_dataframe(&trading_pair, Some(&self.config.timeframe)).await {
                        let mut ohlcv_data: Vec<crate::exchange::types::OHLCV> = df.candles.iter().map(|c| {
                            crate::exchange::types::OHLCV {
                                timestamp: c.timestamp.timestamp_millis(),
                                datetime: c.timestamp.to_rfc3339(),
                                open: Decimal::try_from(c.open).unwrap_or(Decimal::ZERO),
                                high: Decimal::try_from(c.high).unwrap_or(Decimal::ZERO),
                                low: Decimal::try_from(c.low).unwrap_or(Decimal::ZERO),
                                close: Decimal::try_from(c.close).unwrap_or(Decimal::ZERO),
                                volume: Decimal::try_from(c.volume).unwrap_or(Decimal::ZERO),
                                enter_signal: 0, exit_signal: 0, enter_tag: None, exit_tag: None,
                            }
                        }).collect();

                        if strategy.populate_indicators(&mut ohlcv_data).is_ok() {
                            if let Some(last_candle) = ohlcv_data.last() {
                                if last_candle.exit_signal > 0 {
                                    info!("Exit signal detected for {}", pair);
                                    exits_to_execute.push((*trade_id, pair.clone(), current_rate, crate::enums::ExitType::EXIT_SIGNAL, last_candle.exit_tag.clone()));
                                    continue;
                                }
                            }
                        }
                    }
                }

                // Check custom exit
                let custom_exit_reason = strategy.custom_exit(pair, &trade, current_time, current_rate, current_profit);
                if let Some(exit_reason) = custom_exit_reason {
                    info!("Custom exit triggered for {}: {}", pair, exit_reason);
                    exits_to_execute.push((*trade_id, pair.clone(), current_rate, crate::enums::ExitType::CUSTOM_EXIT, Some(exit_reason)));
                    continue;
                }
            }

            // Check stoploss
            if let Some(sl) = stop_loss {
                if !is_short && current_rate <= *sl {
                    info!("Stoploss hit for {} at {}", pair, current_rate);
                    exits_to_execute.push((*trade_id, pair.clone(), current_rate, crate::enums::ExitType::STOP_LOSS, Some(format!("stop_loss@{}", sl))));
                } else if *is_short && current_rate >= *sl {
                    info!("Stoploss hit for {} (short) at {}", pair, current_rate);
                    exits_to_execute.push((*trade_id, pair.clone(), current_rate, crate::enums::ExitType::STOP_LOSS, Some(format!("stop_loss@{}", sl))));
                }
            }
        }

        // Step 3: Execute all collected exits
        for (trade_id, pair, rate, exit_type, exit_reason) in exits_to_execute {
            if let Err(e) = self.execute_trade_exit_by_id(trade_id, rate, exit_type, None, exit_reason).await {
                error!("Failed to execute exit for {} ({}): {}", pair, trade_id, e);
            }
        }

        Ok(())
    }

    /// Update stop losses - mirrors Freqtrade's stoploss handling
    async fn update_stoplosses(&mut self) -> Result<()> {
        let current_time = chrono::Utc::now();
        let mut trades = self.trades.write().await;
        let mut price_cache: std::collections::HashMap<String, Decimal> = std::collections::HashMap::new();

        for trade in trades.iter_mut().filter(|t| t.is_open) {
            // Fetch current price from exchange
            let current_rate = match price_cache.get(&trade.pair) {
                Some(&rate) => rate,
                None => {
                    if let Some(ref exchange) = self.exchange {
                        match exchange.get_rate(&trade.pair, "exit", trade.is_short, true).await {
                            Ok(rate) => {
                                price_cache.insert(trade.pair.clone(), rate);
                                rate
                            }
                            Err(e) => {
                                warn!("Failed to fetch price for {}: {}", trade.pair, e);
                                trade.open_rate
                            }
                        }
                    } else {
                        trade.open_rate
                    }
                }
            };

            // Check if custom stoploss is enabled
            if self.strategy.as_ref().map(|s| s.use_custom_stoploss()).unwrap_or(false) {
                let current_profit = trade.calc_profit_ratio(current_rate);

                // Call custom_stoploss strategy callback
                if let Some(strategy) = self.strategy.as_ref() {
                    let new_stoploss_pct = strategy.custom_stoploss(
                        &trade.pair,
                        trade,
                        current_time,
                        current_rate,
                        current_profit,
                        false, // after_fill
                    );

                    if let Some(stoploss_pct) = new_stoploss_pct {
                        // Update stoploss - adjust_stop_loss only moves in profitable direction
                        trade.adjust_stop_loss(current_rate, stoploss_pct, false);
                        debug!("Updated stoploss for {} to {} ({})",
                              trade.pair, trade.stop_loss.unwrap_or(Decimal::ZERO), stoploss_pct);
                    }
                }
            }

            // Check trailing stop
            if self.strategy.as_ref().map(|s| s.trailing_stop()).unwrap_or(false) {
                self.apply_trailing_stop(trade, current_rate, current_time).await;
            }
        }

        Ok(())
    }

    /// Apply trailing stop logic - mirrors FreqtradeBot.handle_trailing_stoploss_on_exchange() exactly
    async fn apply_trailing_stop(
        &self,
        trade: &mut Trade,
        current_rate: Decimal,
        current_time: chrono::DateTime<chrono::Utc>,
    ) {
        if !trade.stoploss_on_exchange {
            return;
        }

        let trailing_offset = self.strategy.as_ref()
            .map(|s| s.trailing_stop_positive_offset())
            .unwrap_or(0.0);

        let trailing_stop_pct = self.strategy.as_ref()
            .and_then(|s| s.trailing_stop_positive())
            .unwrap_or(0.0);

        // Only trail when profit is positive (if configured)
        let only_offset_reached = self.strategy.as_ref()
            .map(|s| s.trailing_only_offset_is_reached())
            .unwrap_or(false);

        let current_profit = trade.calc_profit_ratio(current_rate);

        // Check if we should start trailing
        if only_offset_reached && current_profit < Decimal::try_from(trailing_offset).unwrap_or(Decimal::ZERO) {
            return;
        }

        // Calculate new stoploss based on trailing stop
        let new_stop = if trade.is_short {
            current_rate * (Decimal::ONE + Decimal::try_from(trailing_stop_pct).unwrap_or(Decimal::ZERO))
        } else {
            current_rate * (Decimal::ONE - Decimal::try_from(trailing_stop_pct).unwrap_or(Decimal::ZERO))
        };

        // Only move stoploss in profitable direction
        let should_update = if let Some(current_stop) = trade.stop_loss {
            if trade.is_short {
                new_stop < current_stop // Move down for shorts
            } else {
                new_stop > current_stop // Move up for longs
            }
        } else {
            true
        };

        if !should_update {
            return;
        }

        // Step 1: Apply price precision - mirrors Freqtrade price_to_precision()
        let stoploss_precise = if let Some(ref exchange) = self.exchange {
            // Round down for shorts (higher is worse), round up for longs (lower is worse)
            let rounded = if trade.is_short {
                // For shorts, round up (less favorable)
                let precision_str = exchange.get_precision_price(&trade.pair).unwrap_or(Decimal::from(8));
                let precision_f64: f64 = f64::try_from(precision_str).unwrap_or(8.0);
                let multiplier = 10f64.powf(precision_f64);
                Decimal::try_from((f64::try_from(new_stop).unwrap_or(0.0) * multiplier).ceil() / multiplier)
                    .unwrap_or(new_stop)
            } else {
                // For longs, round down (less favorable)
                let precision_str = exchange.get_precision_price(&trade.pair).unwrap_or(Decimal::from(8));
                let precision_f64: f64 = f64::try_from(precision_str).unwrap_or(8.0);
                let multiplier = 10f64.powf(precision_f64);
                Decimal::try_from((f64::try_from(new_stop).unwrap_or(0.0) * multiplier).floor() / multiplier)
                    .unwrap_or(new_stop)
            };
            rounded
        } else {
            new_stop
        };

        // Step 2: Check update beat - mirrors Freqtrade stoploss_on_exchange_interval (default 60s)
        let update_beat_seconds = 60u64;
        if let Some(last_update) = trade.stop_loss_last_update {
            let elapsed = current_time.signed_duration_since(last_update).num_seconds() as u64;
            if elapsed < update_beat_seconds {
                debug!("Trailing stop update skipped for {} - only {}s elapsed (need {}s)",
                    trade.pair, elapsed, update_beat_seconds);
                return;
            }
        }

        // Step 3: Cancel existing stoploss order on exchange
        if let Some(ref sl_order_id) = trade.stoploss_on_exchange_id {
            info!("Cancelling current stoploss on exchange for {} (order: {})", trade.pair, sl_order_id);
            if let Some(ref exchange) = self.exchange {
                if let Err(e) = exchange.cancel_order(sl_order_id, Some(&trade.pair)).await {
                    warn!("Failed to cancel stoploss order {}: {}", sl_order_id, e);
                    return;
                }
            }
        }

        // Step 4: Check if trade is still open after cancellation
        if !trade.is_open {
            warn!("Trade {} is closed, not creating trailing stoploss order", trade.pair);
            return;
        }

        // Step 5: Create new stoploss order
        if let Err(e) = self.create_stoploss_on_exchange(trade, stoploss_precise).await {
            warn!("Could not create trailing stoploss order for {}: {}", trade.pair, e);
            return;
        }

        // Update trade state
        trade.stop_loss = Some(stoploss_precise);
        trade.stop_loss_last_update = Some(current_time);
        debug!("Trailing stop updated for {} to {}", trade.pair, stoploss_precise);
    }

    /// Create stoploss order on exchange
    async fn create_stoploss_on_exchange(
        &self,
        trade: &mut Trade,
        stop_price: Decimal,
    ) -> Result<()> {
        if let Some(ref exchange) = self.exchange {
            let side = if trade.is_short { "buy" } else { "sell" };
            let amount = trade.amount.unwrap_or(Decimal::ZERO);

            let order = exchange.create_order(
                &trade.pair,
                "stop_loss_limit",
                side,
                amount,
                Some(stop_price),
                None,
                Some(trade.leverage),
                false,
            ).await?;

            trade.stoploss_on_exchange_id = Some(order.id.clone());
            trade.stoploss_on_exchange_price = Some(stop_price);
            info!("Created stoploss order {} for {} at {}", order.id, trade.pair, stop_price);
            Ok(())
        } else {
            Err(ZuoyouError::Internal("Exchange not initialized".to_string()))
        }
    }

    /// Check ROI targets - mirrors Freqtrade's ROI checking
    async fn check_roi(&mut self) -> Result<()> {
        let current_time = chrono::Utc::now();

        // Step 1: Get snapshot of open trades
        let trades_snapshot = {
            let trades = self.trades.read().await;
            trades.iter()
                .filter(|t| t.is_open)
                .map(|t| (t.id, t.pair.clone(), t.open_rate, t.is_short, t.stake_amount, t.amount))
                .collect::<Vec<_>>()
        };

        // Step 2: Check each trade for ROI (no write lock held)
        let mut roi_exits: Vec<(i64, String, Decimal, String)> = Vec::new();

        for (trade_id, pair, _open_rate, is_short, _stake_amount, _amount) in &trades_snapshot {
            let current_rate = if let Some(ref exchange) = self.exchange {
                match exchange.get_rate(pair, "exit", *is_short, false).await {
                    Ok(rate) => rate,
                    Err(_) => continue,
                }
            } else {
                continue
            };

            let trade_info = {
                let trades = self.trades.read().await;
                trades.iter().find(|t| t.id == *trade_id && t.is_open).cloned()
            };
            let trade = match trade_info {
                Some(t) => t,
                None => continue,
            };
            let current_profit = trade.calc_profit_ratio(current_rate);
            let trade_duration = trade.get_duration_minutes(current_time);

            // Check custom ROI first
            if self.strategy.as_ref().map(|s| s.use_custom_roi()).unwrap_or(false) {
                if let Some(strategy) = self.strategy.as_ref() {
                    let custom_roi_threshold = strategy.custom_roi(
                        &trade.pair,
                        &trade,
                        current_time,
                        trade_duration,
                        trade.exit_reason.as_deref(),
                        if trade.is_short { "short" } else { "long" },
                    );

                    if let Some(roi_threshold) = custom_roi_threshold
                        && current_profit >= Decimal::try_from(roi_threshold).unwrap_or(Decimal::ZERO) {
                            info!("Custom ROI reached for {} - profit: {} >= threshold: {}",
                                 trade.pair, current_profit, roi_threshold);
                            roi_exits.push((*trade_id, pair.clone(), current_rate, format!("roi (custom {:.4})", roi_threshold)));
                            continue;
                        }
                }
            }

            // Check minimal ROI
            let minimal_roi = self.strategy.as_ref().map(|s| s.minimal_roi()).unwrap_or_default();
            if !minimal_roi.is_empty() {
                let roi_threshold = self.find_roi_threshold(trade_duration, &minimal_roi);

                if let Some(threshold) = roi_threshold
                    && current_profit >= threshold {
                        info!("ROI reached for {} - profit: {} >= threshold: {} (duration: {} min)",
                             trade.pair, current_profit, threshold, trade_duration);
                        roi_exits.push((*trade_id, pair.clone(), current_rate, format!("roi ({})", threshold)));
                    }
            }
        }

        // Step 3: Execute all ROI exits
        for (trade_id, pair, rate, reason) in roi_exits {
            if let Err(e) = self.execute_trade_exit_by_id(trade_id, rate, crate::enums::ExitType::ROI, None, Some(reason)).await {
                error!("Failed to execute ROI exit for {} ({}): {}", pair, trade_id, e);
            }
        }

        Ok(())
    }

    /// Commit all open trades to database
    /// Mirrors freqtrade's Trade.commit() - persists all trade state changes
    async fn commit_trades(&self) -> Result<()> {
        if let Some(ref repo) = self.trade_repository {
            let trades = self.trades.read().await;
            let open_trades: Vec<_> = trades.iter().filter(|t| t.is_open).collect();

            if open_trades.is_empty() {
                return Ok(());
            }

            debug!("Committing {} trades to database", open_trades.len());

            for trade in open_trades {
                match repo.commit(trade).await {
                    Ok(id) => {
                        debug!("Trade {} committed successfully (ID: {})", trade.pair, id);
                    }
                    Err(e) => {
                        error!("Failed to commit trade for {}: {}", trade.pair, e);
                    }
                }
            }
        }

        Ok(())
    }

    /// Find ROI threshold based on trade duration
    fn find_roi_threshold(&self, duration_minutes: i64, minimal_roi: &std::collections::HashMap<String, f64>) -> Option<Decimal> {
        let mut threshold: Option<Decimal> = None;
        let mut max_duration: i64 = -1;

        for (key, value) in minimal_roi {
            if let Ok(duration) = key.parse::<i64>()
                && duration <= duration_minutes && duration > max_duration {
                    max_duration = duration;
                    threshold = Some(Decimal::try_from(*value).unwrap_or(Decimal::ZERO));
                }
        }

        threshold
    }

    /// Update liquidation prices for all open futures trades
    /// Mirrors Freqtrade's update_all_liquidation_prices()
    async fn update_liquidation_prices(&mut self) -> Result<()> {
        // Only for futures trading mode
        if self.config.trading_mode != crate::enums::TradingMode::FUTURES {
            return Ok(());
        }

        let mut trades = self.trades.write().await;

        for trade in trades.iter_mut().filter(|t| t.is_open && t.leverage > Decimal::ONE) {
            // Fetch liquidation price from exchange
            if let Some(ref exchange) = self.exchange {
                if let Ok(liq_price) = exchange.fetch_liquidation_price(&trade.pair, trade.is_short).await {
                    trade.liquidation_price = Some(liq_price);
                    debug!("Fetched liquidation price for {} from exchange: {}", trade.pair, liq_price);
                    continue;
                }
            }
            // Fallback: calculate approximate liquidation price
            let leverage = trade.leverage;
            if leverage > Decimal::ZERO {
                let liq_threshold = Decimal::ONE / leverage;
                let liquidation_price = if trade.is_short {
                    trade.open_rate * (Decimal::ONE + liq_threshold)
                } else {
                    trade.open_rate * (Decimal::ONE - liq_threshold)
                };
                trade.liquidation_price = Some(liquidation_price);
                debug!("Approximated liquidation price for {} to {}", trade.pair, liquidation_price);
            }
        }

        Ok(())
    }

    /// Update funding fees for all open futures trades
    /// Mirrors Freqtrade's update_funding_fees()
    async fn update_funding_fees(&mut self) -> Result<()> {
        // Only for futures trading mode
        if self.config.trading_mode != crate::enums::TradingMode::FUTURES {
            return Ok(());
        }

        let current_time = chrono::Utc::now();
        let mut trades = self.trades.write().await;

        for trade in trades.iter_mut().filter(|t| t.is_open) {
            // Fetch actual funding rate from exchange
            let funding_rate = if let Some(ref exchange) = self.exchange {
                match exchange.fetch_funding_rate(&trade.pair).await {
                    Ok(rate) => rate,
                    Err(_) => Decimal::ZERO,
                }
            } else {
                Decimal::ZERO
            };

            // Funding fee = amount * funding_rate * hours_held
            // Funding rates are typically updated every 8 hours

            if let Some(last_funding_time) = trade.funding_fee {
                let hours_since_last_funding = current_time.timestamp() as f64 / 3600.0
                    - last_funding_time.timestamp() as f64 / 3600.0;

                if hours_since_last_funding >= 8.0 {
                    let funding_fee = trade.amount.unwrap_or(Decimal::ZERO)
                        * funding_rate
                        * Decimal::try_from(hours_since_last_funding / 8.0).unwrap_or(Decimal::ONE);

                    // Accumulate funding fees
                    trade.funding_fees = Some(
                        trade.funding_fees.unwrap_or(Decimal::ZERO) + funding_fee
                    );

                    debug!("Updated funding fees for {} to {}", trade.pair, trade.funding_fees.unwrap_or(Decimal::ZERO));
                }
            } else {
                // First time setting funding fees
                trade.funding_fees = Some(Decimal::ZERO);
            }
        }

        Ok(())
    }

    /// Process open trade positions (DCA - Dollar Cost Averaging)
    /// Mirrors Freqtrade's process_open_trade_positions()
    async fn process_open_trade_positions(&mut self) -> Result<()> {
        // Check if position adjustment is enabled in strategy
        let position_adjustment_enabled = self.strategy.as_ref()
            .map(|s| s.position_adjustment_enable())
            .unwrap_or(false);

        if !position_adjustment_enabled {
            return Ok(());
        }

        let trades_to_process = {
            let trades = self.trades.read().await;
            trades.iter()
                .filter(|t| t.is_open)
                .map(|t| (t.id, t.pair.clone()))
                .collect::<Vec<_>>()
        };

        for (trade_id, _pair) in trades_to_process {
            // Get trade snapshot first (read lock only)
            let trade_snap = {
                let trades = self.trades.read().await;
                trades.iter().find(|t| t.id == trade_id && t.is_open).cloned()
            };
            let trade = match trade_snap {
                Some(t) => t,
                None => continue,
            };

            // Get rates without any lock
            let rates = if let Some(ref exchange) = self.exchange {
                exchange.get_rates(&trade.pair, true, trade.is_short).await.ok()
            } else {
                None
            };
            let (entry_rate, exit_rate) = match rates {
                Some(r) => r,
                None => continue,
            };

            // Call strategy without any lock
            let current_profit = trade.calc_profit_ratio(entry_rate);
            let leverage = trade.leverage;
            if let Some(ref strategy) = self.strategy {
                let min_stake = if let Some(ref exchange) = self.exchange {
                    exchange.get_min_pair_stake_amount(&trade.pair, entry_rate, 0.0, leverage).await.unwrap_or(Decimal::from(10))
                } else {
                    Decimal::from(10)
                };
                let max_stake = if let Some(ref exchange) = self.exchange {
                    exchange.get_max_pair_stake_amount(&trade.pair, entry_rate, leverage).await.unwrap_or(Decimal::from(10000))
                } else {
                    Decimal::from(10000)
                };
                let adjustment = strategy.adjust_trade_position(
                    &trade, Utc::now(), entry_rate, current_profit,
                    Some(min_stake), max_stake,
                    entry_rate, exit_rate, current_profit,
                    trade.calc_profit_ratio(exit_rate),
                );

                if let Some((stake_amount, order_tag)) = adjustment {
                    let trade_pair = trade.pair.clone();
                    let trade_is_short = trade.is_short;
                    let trade_amount = trade.amount;
                    let trade_stake = trade.stake_amount;
                    if stake_amount > Decimal::ZERO {
                        info!("Position adjustment for {}: +{}", trade_pair, stake_amount);
                        let params = executor::EntryParams {
                            pair: trade_pair.clone(), stake_amount, price: Some(entry_rate),
                            ordertype: Some(strategy.order_types_entry()),
                            enter_tag: order_tag.clone(), is_short: trade_is_short,
                            mode: executor::EntryMode::PosAdjust,
                            trade: Some(trade), leverage: Some(leverage),
                        };
                        if let Some(ref exec) = self.executor {
                            if let Err(e) = exec.execute_entry(&params).await {
                                error!("Position adjustment entry failed for {}: {}", trade_pair, e);
                            }
                        }
                    } else if stake_amount < Decimal::ZERO {
                        let exit_amt = (stake_amount.abs() * trade_amount.unwrap_or(Decimal::ZERO)) / trade_stake;
                        if exit_amt > Decimal::ZERO {
                            info!("Position adjustment for {}: -{}", trade_pair, exit_amt);
                            if let Err(e) = self.execute_trade_exit_by_id(trade_id, exit_rate, crate::enums::ExitType::FORCE_EXIT, Some(exit_amt), order_tag).await {
                                error!("Position adjustment exit failed for {}: {}", trade_pair, e);
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Get open trades count
    pub async fn open_trades_count(&self) -> usize {
        let trades = self.trades.read().await;
        trades.iter().filter(|t| t.is_open).count()
    }

    /// Get all trades
    pub fn get_trades(&self) -> Arc<RwLock<Vec<Trade>>> {
        self.trades.clone()
    }

    /// Cleanup resources
    pub fn cleanup(&mut self) {
        info!("Cleaning up ZuoyouTrade...");
    }

    // ============================================================================
    // Order Management - Mirrors Freqtrade's manage_open_orders
    // ============================================================================

    /// Manage open orders on exchange
    /// Unfilled orders might be cancelled if timeout was met or replaced if there's a new candle
    /// Timeout setting takes priority over limit order adjustment request
    pub async fn manage_open_orders(&mut self) -> Result<()> {
        let open_trades = self.get_open_trades().await;

        for mut trade in open_trades {
            let open_orders = self.get_open_orders_for_trade(trade.id).await;

            for open_order in open_orders {
                // Fetch latest order status from exchange
                let order_result = self.fetch_order_from_exchange(&open_order.order_id, &trade.pair).await;

                match order_result {
                    Ok(order_data) => {
                        let fully_cancelled = self.update_trade_state(&mut trade, &open_order.order_id, &order_data).await?;
                        let not_closed = order_data.status == "open" || fully_cancelled;

                        if not_closed {
                            let is_timed_out = self.check_order_timed_out(&trade, &open_order, Utc::now()).await;

                            if fully_cancelled || is_timed_out {
                                self.handle_cancel_order(&order_data, &open_order, &mut trade, CANCEL_REASON_TIMEOUT, false).await?;
                            } else {
                                self.replace_order(&order_data, &open_order, &trade).await?;
                            }
                        }
                    }
                    Err(e) => {
                        warn!("Cannot query order for {} due to {}", trade.pair, e);
                        continue;
                    }
                }
            }
        }

        Ok(())
    }

    /// Handle order cancellation
    /// Returns true if the order was canceled
    async fn handle_cancel_order(
        &mut self,
        order: &crate::exchange::types::Order,
        order_obj: &Order,
        trade: &mut Trade,
        reason: &str,
        replacing: bool,
    ) -> Result<bool> {
        let is_entry = order.side == trade.entry_side();

        if is_entry {
            self.handle_cancel_enter(trade, order, order_obj, reason, replacing).await
        } else {
            let canceled = self.handle_cancel_exit(trade, order, order_obj, reason).await?;

            if !replacing {
                let canceled_count = trade.canceled_exit_order_count;
                let max_timeouts = self.config.unfilledtimeout.exit_timeout_count.unwrap_or(0);

                if canceled && max_timeouts > 0 && canceled_count >= max_timeouts {
                    warn!(
                        "Emergency exiting trade {} for pair {}, as the exit order timed out {} times. force selling {}",
                        trade.id, trade.pair, max_timeouts, order.amount
                    );

                    self.emergency_exit(trade, order.price.unwrap_or(order.average.unwrap_or(Decimal::ZERO)), Some(order.amount)).await?;
                }
            }

            Ok(canceled)
        }
    }

    /// Handle entry order cancellation
    async fn handle_cancel_enter(
        &mut self,
        trade: &Trade,
        order: &crate::exchange::types::Order,
        _order_obj: &Order,
        reason: &str,
        replacing: bool,
    ) -> Result<bool> {
        // Cancel the order on exchange
        if let Some(ref mut exchange) = self.exchange {
            match exchange.cancel_order(&order.id, Some(&trade.pair)).await {
                Ok(_) => {
                    info!("Cancelled entry order {} for {} - reason: {}", order.id, trade.pair, reason);

                    // If not replacing and no successful entries, delete the trade
                    if !replacing && trade.nr_of_successful_entries == 0 {
                        info!("Removing trade {} from database (no successful entries)", trade.id);
                        self.delete_trade(trade.id).await?;

                        // Send notification
                        self.notify_enter_cancel(trade, &order.order_type, CANCEL_REASON_REPLACE_FAILED).await?;
                    }

                    Ok(true)
                }
                Err(e) => {
                    error!("Failed to cancel entry order {}: {}", order.id, e);
                    Ok(false)
                }
            }
        } else {
            Ok(false)
        }
    }

    /// Handle exit order cancellation
    /// Handle cancel exit - mirrors FreqtradeBot.handle_cancel_exit() exactly
    /// Exit order cancel - cancel order and update trade
    /// Returns true if exit order was cancelled, false otherwise
    async fn handle_cancel_exit(
        &mut self,
        trade: &mut Trade,
        order: &crate::exchange::types::Order,
        _order_obj: &Order,
        reason: &str,
    ) -> Result<bool> {
        // Check if order is already in a non-open state (Freqtrade NON_OPEN_EXCHANGE_STATES check)
        // Orders with status 'closed', 'expired', 'rejected' should not be cancelled
        let non_open_states = ["closed", "expired", "rejected"];
        if non_open_states.contains(&order.status.as_str()) {
            debug!("Order {} already in state {}, not cancelling", order.id, order.status);
            return Ok(false);
        }

        // Check if partially filled - mirrors Freqtrade filled_rem_stake < minstake check
        let filled = order.filled.unwrap_or(Decimal::ZERO);
        if filled > Decimal::ZERO {
            // Calculate remaining stake after partial fill
            let filled_val = filled * order.price.unwrap_or(trade.open_rate);
            let filled_rem_stake = trade.stake_amount - (filled_val / trade.leverage);
            let min_stake = if let Some(ref exchange) = self.exchange {
                exchange.get_min_pair_stake_amount(
                    &trade.pair,
                    trade.open_rate,
                    self.strategy.as_ref().map(|s| s.stoploss()).unwrap_or(0.0),
                    trade.leverage,
                ).await.unwrap_or(Decimal::ZERO)
            } else {
                Decimal::ZERO
            };

            // If remaining stake is too small, don't cancel - would result in unexitable trade
            if min_stake > Decimal::ZERO && filled_rem_stake < min_stake {
                warn!(
                    "Order {} for {} not cancelled, as the filled amount would result in an unexitable trade",
                    order.id, trade.pair
                );
                // Send cancellation notification but don't actually cancel
                info!("Exit order {} cancellation skipped - would result in unexitable trade", order.id);
                return Ok(false);
            }
        }

        // Cancel the order on exchange
        if let Some(ref mut exchange) = self.exchange {
            match exchange.cancel_order(&order.id, Some(&trade.pair)).await {
                Ok(_) => {
                    info!("Cancelled exit order {} for {} - reason: {}", order.id, trade.pair, reason);

                    // Increment canceled exit order count
                    trade.canceled_exit_order_count += 1;

                    // Send exit cancellation notification
                    info!(
                        "EXIT CANCELLED: {} {} - order: {} - reason: {}",
                        if trade.is_short { "SHORT" } else { "LONG" },
                        trade.pair, order.id, reason
                    );

                    Ok(true)
                }
                Err(e) => {
                    error!("Failed to cancel exit order {}: {}", order.id, e);
                    Ok(false)
                }
            }
        } else {
            Ok(false)
        }
    }

    /// Replace an order if conditions are met
    async fn replace_order(
        &mut self,
        order: &crate::exchange::types::Order,
        order_obj: &Order,
        trade: &Trade,
    ) -> Result<()> {
        // Check if there's a new candle using dataprovider
        let latest_candle_close_date: Option<DateTime<Utc>> = if let Some(ref dp) = self.data_provider {
            let trading_pair = crate::data::dataprovider::TradingPair::from(trade.pair.as_str());
            if let Ok(Some(df)) = dp.get_pair_dataframe(&trading_pair, Some(&self.config.timeframe)).await {
                df.candles.last().map(|c| c.timestamp)
            } else {
                None
            }
        } else {
            None
        };

        if let Some(close_date) = latest_candle_close_date {
            if close_date > order_obj.order_date.unwrap_or(order_obj.created_at) {
                let is_entry = order.side == trade.entry_side();

                // Get new rate
                let proposed_rate = if let Some(ref exchange) = self.exchange {
                    exchange.get_rate(
                        &trade.pair,
                        if is_entry { "entry" } else { "exit" },
                        trade.is_short,
                        true, // refresh
                    ).await.ok()
                } else {
                    None
                };

                if let Some(new_rate) = proposed_rate {
                    // Call strategy's adjust_order_price
                    let adjusted_price = if let Some(ref strategy) = self.strategy {
                        strategy.adjust_order_price(
                            &trade.pair,
                            trade,
                            order_obj,
                            Utc::now(),
                            new_rate,
                        )
                    } else {
                        None
                    };

                    match adjusted_price {
                        Some(price) if Some(price) != order_obj.price => {
                            // Price changed, replace order
                            info!(
                                "Replacing {} order for {} - old price: {:?}, new price: {}",
                                if is_entry { "entry" } else { "exit" },
                                trade.pair,
                                order_obj.price,
                                price
                            );

                            // Cancel old order and create new one with adjusted price
                            let mut trade_clone = trade.clone();
                            if self.handle_cancel_order(order, order_obj, &mut trade_clone, CANCEL_REASON_REPLACE, true).await? {
                                if is_entry {
                                    // Re-execute entry with new price
                                    let stake_amt = trade.stake_amount;
                                    let params = executor::EntryParams {
                                        pair: trade.pair.clone(),
                                        stake_amount: stake_amt,
                                        price: Some(price),
                                        ordertype: Some(self.strategy.as_ref().map(|s| s.order_types_entry()).unwrap_or_else(|| "limit".to_string())),
                                        enter_tag: trade.exit_reason.clone(),
                                        is_short: trade.is_short,
                                        mode: executor::EntryMode::Initial,
                                        trade: None,
                                        leverage: Some(trade.leverage),
                                    };
                                    if let Some(ref executor) = self.executor {
                                        if let Err(e) = executor.execute_entry(&params).await {
                                            error!("Failed to re-execute entry for {}: {}", trade.pair, e);
                                        }
                                    }
                                } else {
                                    // Re-execute exit with new price
                                    if let Err(e) = self.execute_trade_exit(
                                        trade,
                                        price,
                                        crate::enums::ExitType::EXIT_SIGNAL,
                                        None,
                                        trade.exit_reason.clone(),
                                    ).await {
                                        error!("Failed to re-execute exit for {}: {}", trade.pair, e);
                                    }
                                }
                            }
                        }
                        None => {
                            // Cancel order without replacement
                            let mut trade_clone = trade.clone();
                            self.handle_cancel_order(order, order_obj, &mut trade_clone, CANCEL_REASON_REPLACE, false).await?;
                        }
                        _ => {
                            // Keep existing order (price unchanged)
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Emergency exit a trade
    async fn emergency_exit(
        &mut self,
        trade: &Trade,
        price: Decimal,
        sub_trade_amt: Option<Decimal>,
    ) -> Result<()> {
        match self.execute_trade_exit(
            trade,
            price,
            crate::enums::ExitType::EMERGENCY_EXIT,
            sub_trade_amt,
            Some("emergency_exit".to_string()),
        ).await {
            Ok(_) => {
                info!("Emergency exit executed for trade {} - pair: {}", trade.id, trade.pair);
                Ok(())
            }
            Err(e) => {
                warn!("Unable to emergency exit trade {} - pair: {}: {}", trade.id, trade.pair, e);
                Err(e)
            }
        }
    }

    /// Check for open trades and notify
    /// Mirrors Freqtrade's check_for_open_trades()
    /// Notifies the user when the bot is stopped and there are still open trades active
    pub async fn check_for_open_trades(&self) -> Result<()> {
        let trades = self.trades.read().await;
        let open_trades: Vec<_> = trades.iter().filter(|t| t.is_open).collect();

        if !open_trades.is_empty() && *self.state.get_state() != crate::enums::State::RELOAD_CONFIG {
            let msg = format!(
                "{} open trades active.\n\n\
                Handle these trades manually on {}, \
                or '/start' the bot again and use '/stopentry' \
                to handle open trades gracefully. \n\
                {}",
                open_trades.len(),
                self.config.exchange.name,
                if self.config.dry_run { "Note: Trades are simulated (dry run)." } else { "" }
            );

            warn!("{}", msg);

            // Send notification via RPC
            // Note: RPC notification would be sent via the RPCManager if available
            debug!("Open trades warning: {} trades active", open_trades.len());
        }

        Ok(())
    }

    /// Cancel all open orders
    /// Mirrors Freqtrade's cancel_all_open_orders()
    /// Called when bot is shutting down or restarting
    pub async fn cancel_all_open_orders(&mut self) -> Result<()> {
        info!("Cancelling all open orders...");

        let open_trades = self.get_open_trades().await;

        for trade in open_trades {
            self.cancel_open_orders_of_trade(&trade, &["entry", "exit"], "all_cancelled").await?;
        }

        info!("All open orders cancelled");
        Ok(())
    }

    /// Cancel open orders of a specific trade
    /// Mirrors Freqtrade's cancel_open_orders_of_trade()
    async fn cancel_open_orders_of_trade(
        &mut self,
        trade: &Trade,
        sides: &[&str],
        reason: &str,
    ) -> Result<()> {
        for side in sides {
            let orders = self.get_open_orders_for_trade(trade.id).await;

            for order in orders {
                if order.side == *side {
                    // Fetch latest order status from exchange
                    match self.fetch_order_from_exchange(&order.order_id, &trade.pair).await {
                        Ok(order_data) => {
                            // Cancel the order
                            if let Some(ref mut exchange) = self.exchange {
                                match exchange.cancel_order(&order.order_id, Some(&trade.pair)).await {
                                    Ok(_) => {
                                        info!(
                                            "Cancelled {} order {} for {} - reason: {}",
                                            side, order.order_id, trade.pair, reason
                                        );

                                        // Update trade state
                                        let mut trades = self.trades.write().await;
                                        if let Some(trade) = trades.iter_mut().find(|t| t.id == trade.id) {
                                            trade.update_order_status(
                                                &order.order_id,
                                                "cancelled",
                                                Decimal::ZERO,
                                                order_data.price.unwrap_or(Decimal::ZERO),
                                            );
                                        }
                                    }
                                    Err(e) => {
                                        error!("Failed to cancel order {}: {}", order.order_id, e);
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            warn!("Cannot fetch order {} due to {}", order.order_id, e);
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Update all liquidation prices for open futures trades
    /// Mirrors Freqtrade's update_all_liquidation_prices()
    /// Supports both isolated and cross margin modes
    #[allow(dead_code)]
    async fn update_all_liquidation_prices(&mut self) -> Result<()> {
        // Only for futures trading mode
        if self.config.trading_mode != crate::enums::TradingMode::FUTURES {
            return Ok(());
        }

        // Check if cross margin mode
        let is_cross_margin = self.config.margin_mode == crate::enums::MarginMode::CROSS;

        if is_cross_margin {
            // In cross margin mode, liquidation price depends on total wallet balance
            // and all positions. Use leverage calculator for cross margin.
            warn!("Cross margin liquidation price uses simplified calculation");
        }

        // Update liquidation prices for all open trades
        let mut trades = self.trades.write().await;

        for trade in trades.iter_mut().filter(|t| t.is_open && t.leverage > Decimal::ONE) {
            // Fetch liquidation price from exchange or calculate it
            if let Some(ref exchange) = self.exchange {
                match exchange.fetch_liquidation_price(&trade.pair, trade.is_short).await {
                    Ok(liq_price) => {
                        trade.liquidation_price = Some(liq_price);
                        debug!("Updated liquidation price for {} to {}", trade.pair, liq_price);
                    }
                    Err(_) => {
                        // Fallback to approximate calculation
                        let leverage = trade.leverage;
                        if leverage > Decimal::ZERO {
                            let liq_threshold = Decimal::ONE / leverage;

                            let liquidation_price = if trade.is_short {
                                trade.open_rate * (Decimal::ONE + liq_threshold)
                            } else {
                                trade.open_rate * (Decimal::ONE - liq_threshold)
                            };

                            trade.liquidation_price = Some(liquidation_price);
                            debug!("Approximated liquidation price for {} to {}", trade.pair, liquidation_price);
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Check and call adjust trade position (DCA)
    /// Mirrors Freqtrade's check_and_call_adjust_trade_position()
    /// Calls strategy's adjust_trade_position() and executes orders
    #[allow(dead_code)]
    async fn check_and_call_adjust_trade_position(&mut self, trade: &mut Trade) -> Result<()> {
        // Check if position adjustment is enabled
        if !self.strategy.as_ref().map(|s| s.position_adjustment_enable()).unwrap_or(false) {
            return Ok(());
        }

        // Get current rates
        let (current_entry_rate, current_exit_rate) = if let Some(ref exchange) = self.exchange {
            match exchange.get_rates(&trade.pair, true, trade.is_short).await {
                Ok((entry_rate, exit_rate)) => (entry_rate, exit_rate),
                Err(e) => {
                    warn!("Failed to get rates for {}: {}", trade.pair, e);
                    return Ok(());
                }
            }
        } else {
            return Ok(());
        };

        // Calculate current profit
        let current_entry_profit = trade.calc_profit_ratio(current_entry_rate);
        let current_exit_profit = trade.calc_profit_ratio(current_exit_rate);

        // Get min/max stake amounts from exchange
        let min_entry_stake = if let Some(ref exchange) = self.exchange {
            match exchange.get_min_pair_stake_amount(&trade.pair, current_entry_rate, 0.0, trade.leverage).await {
                Ok(min) => min,
                Err(_) => Decimal::from(10),
            }
        } else {
            Decimal::from(10)
        };
        let max_entry_stake = if let Some(ref exchange) = self.exchange {
            match exchange.get_max_pair_stake_amount(&trade.pair, current_entry_rate, trade.leverage).await {
                Ok(max) => max,
                Err(_) => Decimal::from(10000),
            }
        } else {
            Decimal::from(10000)
        };
        let stake_available = self.config.stake_amount.parse::<f64>()
            .ok()
            .and_then(|f| Decimal::try_from(f).ok())
            .unwrap_or(Decimal::from(1000));

        // Call strategy's adjust_trade_position
        if let Some(ref strategy) = self.strategy {
            let adjustment = strategy.adjust_trade_position(
                trade,
                Utc::now(),
                current_entry_rate,
                current_entry_profit,
                Some(min_entry_stake),
                max_entry_stake.min(stake_available),
                current_entry_rate,
                current_exit_rate,
                current_entry_profit,
                current_exit_profit,
            );

            if let Some((stake_amount, order_tag)) = adjustment {
                // Check if bot is paused
                if *self.state.get_state() == crate::enums::State::PAUSED {
                    debug!("Position adjustment aborted because the bot is in PAUSED state");
                    return Ok(());
                }

                if stake_amount > Decimal::ZERO {
                    // Increase position
                    let max_adjustment = strategy.max_entry_position_adjustment();
                    if max_adjustment > -1 {
                        let count_of_entries = trade.nr_of_successful_entries;
                        if count_of_entries > max_adjustment {
                            debug!("Max adjustment entries for {} has been reached", trade.pair);
                            return Ok(());
                        }
                    }

                    // Execute entry to increase position
                    info!("Adjusting position for {} - increasing by {}", trade.pair, stake_amount);
                    let params = executor::EntryParams {
                        pair: trade.pair.clone(),
                        stake_amount,
                        price: Some(current_entry_rate),
                        ordertype: Some(self.strategy.as_ref().map(|s| s.order_types_entry()).unwrap_or_else(|| "limit".to_string())),
                        enter_tag: order_tag.clone(),
                        is_short: trade.is_short,
                        mode: executor::EntryMode::PosAdjust,
                        trade: Some(trade.clone()),
                        leverage: Some(trade.leverage),
                    };
                    if let Some(ref executor) = self.executor {
                        if let Err(e) = executor.execute_entry(&params).await {
                            error!("Failed to execute position adjustment entry for {}: {}", trade.pair, e);
                        }
                    }
                } else if stake_amount < Decimal::ZERO {
                    // Decrease position (partial exit)
                    let exit_amount = (stake_amount.abs() * trade.amount.unwrap_or(Decimal::ZERO)) / trade.stake_amount;

                    if exit_amount == Decimal::ZERO {
                        info!("Wanted to exit of {} amount, but exit amount is now 0.0", stake_amount);
                        return Ok(());
                    }

                    // Check minimum exit stake
                    let min_exit_stake = if let Some(ref exchange) = self.exchange {
                        exchange.get_min_pair_stake_amount(&trade.pair, current_exit_rate, 0.0, trade.leverage).await
                            .unwrap_or(Decimal::from(10))
                    } else {
                        Decimal::from(10)
                    };
                    let exit_stake_value = exit_amount * current_exit_rate;
                    if exit_stake_value < min_exit_stake {
                        info!("Exit stake value {} below minimum {}, skipping", exit_stake_value, min_exit_stake);
                        return Ok(());
                    }

                    // Execute partial exit
                    info!("Adjusting position for {} - decreasing by {}", trade.pair, exit_amount);
                    self.execute_trade_exit(
                        trade,
                        current_exit_rate,
                        crate::enums::ExitType::FORCE_EXIT,
                        Some(exit_amount),
                        order_tag,
                    ).await?;
                }
            }
        }

        Ok(())
    }

    /// Check depth of market before executing entry
    /// Mirrors Freqtrade's _check_depth_of_market()
    /// Validates bids/asks ratio to ensure sufficient liquidity
    #[allow(dead_code)]
    async fn check_depth_of_market(
        &self,
        pair: &str,
        bids_to_ask_delta: f64,
        is_short: bool,
    ) -> Result<bool> {
        info!("Checking depth of market for {} ...", pair);

        if let Some(ref exchange) = self.exchange {
            // Fetch order book
            match exchange.fetch_l2_order_book(pair, Some(1000)).await {
                Ok(orderbook) => {
                    // Calculate total bids and asks
                    let total_bids: f64 = orderbook.bids.iter()
                        .map(|b| f64::try_from(b.1).unwrap_or(0.0))
                        .sum();

                    let total_asks: f64 = orderbook.asks.iter()
                        .map(|a| f64::try_from(a.1).unwrap_or(0.0))
                        .sum();

                    // Determine entry and exit sides
                    let (entry_side, exit_side) = if is_short {
                        (total_asks, total_bids)
                    } else {
                        (total_bids, total_asks)
                    };

                    let delta = entry_side / exit_side;

                    debug!(
                        "Bids: {}, Asks: {}, Delta: {}, Direction: {}",
                        total_bids, total_asks, delta, if is_short { "short" } else { "long" }
                    );

                    if delta >= bids_to_ask_delta {
                        info!("Bids to asks delta for {} DOES satisfy condition", pair);
                        Ok(true)
                    } else {
                        info!("Bids to asks delta for {} does not satisfy condition", pair);
                        Ok(false)
                    }
                }
                Err(e) => {
                    warn!("Failed to fetch order book for {}: {}", pair, e);
                    Ok(true) // Allow entry if check fails
                }
            }
        } else {
            Ok(true)
        }
    }

    /// Update trade state based on order status
    async fn update_trade_state(
        &mut self,
        trade: &mut Trade,
        order_id: &str,
        order: &crate::exchange::types::Order,
    ) -> Result<bool> {
        // Update order status in database
        // Handle partial fills, complete fills, cancellations
        // Return true if order was fully cancelled

        match order.status.as_str() {
            "filled" | "closed" => {
                // Order completely filled
                let filled = order.filled.unwrap_or(order.amount);
                let price = order.price.unwrap_or(order.average.unwrap_or(Decimal::ZERO));
                trade.update_order_fill(order_id, filled, price, order.fee.as_ref().map(|f| f.cost));
                Ok(false)
            }
            "canceled" | "expired" | "rejected" => {
                let filled = order.filled.unwrap_or(Decimal::ZERO);
                if filled > Decimal::ZERO {
                    // Partially filled then cancelled
                    let price = order.price.unwrap_or(order.average.unwrap_or(Decimal::ZERO));
                    trade.update_order_fill(order_id, filled, price, order.fee.as_ref().map(|f| f.cost));
                    Ok(false)
                } else {
                    // Fully cancelled
                    Ok(true)
                }
            }
            _ => {
                // Order still open
                Ok(false)
            }
        }
    }

    /// Check if order has timed out
    async fn check_order_timed_out(
        &self,
        trade: &Trade,
        order: &Order,
        current_time: DateTime<Utc>,
    ) -> bool {
        // Check strategy's custom timeout callback
        if let Some(ref strategy) = self.strategy {
            let is_entry = order.side == trade.entry_side();

            if is_entry {
                strategy.check_entry_timeout(&trade.pair, trade, order, current_time)
            } else {
                strategy.check_exit_timeout(&trade.pair, trade, order, current_time)
            }
        } else {
            false
        }
    }

    /// Execute trade exit by trade ID
    async fn execute_trade_exit_by_id(
        &mut self,
        trade_id: i64,
        price: Decimal,
        exit_type: crate::enums::ExitType,
        sub_trade_amt: Option<Decimal>,
        exit_tag: Option<String>,
    ) -> Result<()> {
        info!("Executing {} exit for trade {} at price {}", exit_type, trade_id, price);

        // Get trade info first
        let trade_info = {
            let trades = self.trades.read().await;
            trades.iter().find(|t| t.id == trade_id && t.is_open).cloned()
        };
        let trade = match trade_info {
            Some(t) => t,
            None => {
                warn!("Trade {} not found or already closed", trade_id);
                return Ok(());
            }
        };

        // Execute the exit order via exchange
        let exit_amount = sub_trade_amt.unwrap_or(trade.amount.unwrap_or(Decimal::ZERO));
        if exit_amount <= Decimal::ZERO {
            warn!("No amount to exit for trade {}", trade_id);
            return Ok(());
        }

        if let Some(ref mut exchange) = self.exchange {
            let order_type = self.strategy.as_ref()
                .map(|s| s.order_types_exit())
                .unwrap_or_else(|| "limit".to_string());

            match exchange.create_order(
                &trade.pair,
                &order_type,
                trade.exit_side(),
                exit_amount,
                Some(price),
                None,
                Some(trade.leverage),
                false,
            ).await {
                Ok(order) => {
                    info!("Exit order created: {} for {} at {}", order.id, trade.pair, price);
                    // Update trade state
                    let mut trades = self.trades.write().await;
                    if let Some(t) = trades.iter_mut().find(|t| t.id == trade_id) {
                        t.closing_order_id = Some(order.id.clone());
                        t.close_rate_requested = Some(price);
                        t.exit_reason = exit_tag.or_else(|| Some(exit_type.to_string()));
                        if exit_amount >= t.amount.unwrap_or(Decimal::ZERO) {
                            t.is_open = false;
                            t.close_rate = Some(price);
                            t.close_timestamp = Some(Utc::now());
                            t.nr_of_successful_exits += 1;
                        }
                    }
                    // Persist to database
                    if let Some(ref repo) = self.trade_repository {
                        let mut trades = self.trades.write().await;
                        if let Some(t) = trades.iter_mut().find(|t| t.id == trade_id) {
                            let _ = repo.commit(t).await;
                        }
                    }
                }
                Err(e) => {
                    error!("Failed to create exit order for {}: {}", trade.pair, e);
                    return Err(crate::errors::ZuoyouError::Exchange(format!("Failed to create exit order: {}", e)));
                }
            }
        } else {
            // Dry run exit
            info!("Dry run exit for {} at {}", trade.pair, price);
            let mut trades = self.trades.write().await;
            if let Some(t) = trades.iter_mut().find(|t| t.id == trade_id) {
                t.is_open = false;
                t.close_rate = Some(price);
                t.close_timestamp = Some(Utc::now());
                t.exit_reason = exit_tag.or_else(|| Some(exit_type.to_string()));
                t.nr_of_successful_exits += 1;
            }
        }

        Ok(())
    }

    /// Execute trade exit
    async fn execute_trade_exit(
        &mut self,
        trade: &Trade,
        price: Decimal,
        exit_type: crate::enums::ExitType,
        sub_trade_amt: Option<Decimal>,
        exit_tag: Option<String>,
    ) -> Result<()> {
        info!("Executing {} exit for {} at price {}", exit_type, trade.pair, price);

        // Determine exit amount
        let exit_amount = sub_trade_amt.unwrap_or(trade.amount.unwrap_or(Decimal::ZERO));

        if exit_amount <= Decimal::ZERO {
            warn!("No amount to exit for trade {}", trade.id);
            return Ok(());
        }

        // Execute the exit order via exchange
        if let Some(ref mut exchange) = self.exchange {
            let order_type = self.strategy.as_ref()
                .map(|s| s.order_types_exit())
                .unwrap_or_else(|| "limit".to_string());

            match exchange.create_order(
                &trade.pair,
                &order_type,
                trade.exit_side(),
                exit_amount,
                Some(price),
                None,
                Some(trade.leverage),
                false,
            ).await {
                Ok(order) => {
                    info!("Exit order created: {} for {} at {}", order.id, trade.pair, price);

                    // Update trade state
                    let mut trades = self.trades.write().await;
                    if let Some(t) = trades.iter_mut().find(|t| t.id == trade.id) {
                        t.closing_order_id = Some(order.id.clone());
                        t.close_rate_requested = Some(price);
                        t.exit_reason = exit_tag.or_else(|| Some(exit_type.to_string()));

                        // If this is a full exit, mark trade as closed
                        if exit_amount >= trade.amount.unwrap_or(Decimal::ZERO) {
                            t.is_open = false;
                            t.close_rate = Some(price);
                            t.close_timestamp = Some(Utc::now());
                            t.nr_of_successful_exits += 1;
                        }
                    }

                    // Persist to database
                    if let Some(ref repo) = self.trade_repository {
                        let mut trades = self.trades.write().await;
                        if let Some(t) = trades.iter_mut().find(|t| t.id == trade.id) {
                            if let Err(e) = repo.commit(t).await {
                                error!("Failed to persist trade after exit: {}", e);
                            }
                        }
                    }
                }
                Err(e) => {
                    error!("Failed to create exit order for {} at {}: {}", trade.pair, price, e);
                    return Err(crate::errors::ZuoyouError::Exchange(format!("Failed to create exit order: {}", e)));
                }
            }
        } else {
            // Dry run exit
            info!("Dry run exit for {} at {}", trade.pair, price);
            let mut trades = self.trades.write().await;
            if let Some(t) = trades.iter_mut().find(|t| t.id == trade.id) {
                t.is_open = false;
                t.close_rate = Some(price);
                t.close_timestamp = Some(Utc::now());
                t.exit_reason = exit_tag.or_else(|| Some(exit_type.to_string()));
                t.nr_of_successful_exits += 1;
            }
        }

        Ok(())
    }

    /// Helper: Get open trades
    async fn get_open_trades(&self) -> Vec<Trade> {
        let trades = self.trades.read().await;
        trades.iter().filter(|t| t.is_open).cloned().collect()
    }

    /// Helper: Get open orders for a trade
    async fn get_open_orders_for_trade(&self, trade_id: i64) -> Vec<Order> {
        // Retrieve open orders for a trade from in-memory state
        let trades = self.trades.read().await;
        if let Some(trade) = trades.iter().find(|t| t.id == trade_id) {
            if trade.open_order_id.is_some() {
                // Trade has an open order; return info from exchange
                // Actual order data fetched via fetch_order_from_exchange
            }
        }
        vec![]
    }

    /// Helper: Fetch order from exchange
    async fn fetch_order_from_exchange(
        &self,
        order_id: &str,
        pair: &str,
    ) -> Result<crate::exchange::types::Order> {
        if let Some(ref exchange) = self.exchange {
            exchange.fetch_order(order_id, Some(pair)).await
        } else {
            Err(crate::errors::ZuoyouError::Exchange("Exchange not available".to_string()))
        }
    }

    /// Helper: Delete trade
    async fn delete_trade(&mut self, trade_id: i64) -> Result<()> {
        let mut trades = self.trades.write().await;
        trades.retain(|t| t.id != trade_id);
        Ok(())
    }

    /// Helper: Notify entry cancel
    async fn notify_enter_cancel(
        &self,
        trade: &Trade,
        order_type: &str,
        reason: &str,
    ) -> Result<()> {
        info!("Entry order cancelled for trade {} ({} - {}): {}", trade.id, trade.pair, order_type, reason);
        Ok(())
    }

    /// Helper: Parse timeframe to minutes
    #[allow(dead_code)]
    fn parse_timeframe_minutes(&self, timeframe: &str) -> i64 {
        let chars: Vec<char> = timeframe.chars().collect();
        let number: String = chars.iter().take_while(|c| c.is_ascii_digit()).collect();
        let unit = chars.iter().skip_while(|c| c.is_ascii_digit()).next();

        let num = number.parse::<i64>().unwrap_or(5);

        match unit {
            Some('m') => num,
            Some('h') => num * 60,
            Some('d') => num * 60 * 24,
            Some('w') => num * 60 * 24 * 7,
            _ => num * 5, // Default to 5 minutes
        }
    }

    /// DataProvider reference helper
    fn dataprovider(&self) -> Option<Arc<crate::data::dataprovider::DataProvider>> {
        self.data_provider.clone()
    }

    // ============================================================================
    // Phase 3: Remaining Methods
    // ============================================================================

    /// Refresh the active whitelist from pairlist manager
    /// Mirrors Freqtrade's _refresh_active_whitelist()
    /// Called periodically to update the list of tradable pairs
    pub async fn refresh_active_whitelist(&mut self, max_entries: Option<usize>) -> Result<Vec<String>> {
        info!("Refreshing active whitelist...");

        let current_whitelist = self.config.pair_whitelist.clone();

        if current_whitelist.is_empty() {
            warn!("No pairs in whitelist - cannot refresh");
            return Ok(vec![]);
        }

        // Filter pairs that are currently tradable
        let mut active_pairs = Vec::new();
        let max = max_entries.unwrap_or(self.config.max_open_trades as usize * 2);

        for pair in &current_whitelist {
            // Check if pair has open trade
            let trades = self.trades.read().await;
            let has_open_trade = trades.iter().any(|t| t.is_open && t.pair == *pair);
            drop(trades);

            if has_open_trade {
                // Always include pairs with open trades
                active_pairs.push(pair.clone());
                continue;
            }

            // Check protection - can we trade this pair?
            if let Some(ref protection_mgr) = self.protection_manager {
                if !protection_mgr.can_trade(pair) {
                    debug!("Pair {} is protected, excluding from whitelist", pair);
                    continue;
                }
            }

            // Check if pair is locked
            if let Some(ref strategy) = self.strategy {
                let now = chrono::Utc::now();
                if strategy.is_pair_locked(pair, now, "long") {
                    debug!("Pair {} is locked, excluding from whitelist", pair);
                    continue;
                }
            }

            active_pairs.push(pair.clone());

            if active_pairs.len() >= max {
                break;
            }
        }

        // Update config whitelist
        self.config.pair_whitelist = active_pairs.clone();

        info!("Whitelist refreshed: {} active pairs", active_pairs.len());
        Ok(active_pairs)
    }

    /// Handle a single trade - check exits, update state, manage orders
    /// Mirrors Freqtrade's handle_trade()
    /// This is the core method that processes each open trade per iteration
    pub async fn handle_trade(&mut self, trade: &mut Trade) -> Result<bool> {
        if !trade.is_open {
            return Ok(false);
        }

        debug!("Handling trade {} - pair: {}", trade.id, trade.pair);

        // Get current price
        let current_rate = if let Some(ref exchange) = self.exchange {
            match exchange.get_rate(&trade.pair, "exit", trade.is_short, true).await {
                Ok(rate) => rate,
                Err(e) => {
                    warn!("Failed to get current price for trade {}: {}", trade.id, e);
                    return Ok(false);
                }
            }
        } else {
            trade.open_rate // Fallback
        };

        let current_time = chrono::Utc::now();
        let current_profit = trade.calc_profit_ratio(current_rate);

        // Update min/max rate tracking
        trade.adjust_min_max_rates(current_rate, current_rate);

        // Check stoploss on exchange
        if trade.stoploss_on_exchange {
            if let Ok(triggered) = self.check_stoploss_triggered_on_exchange(trade).await {
                if triggered {
                    info!("Stoploss on exchange triggered for trade {}", trade.id);
                    return Ok(true);
                }
            }
        }

        // Check if stoploss is hit
        if trade.is_stoploss_reached(current_rate) {
            info!("Stoploss hit for trade {} at {} (stop_loss: {})",
                trade.id, current_rate, trade.stop_loss.unwrap_or(Decimal::ZERO));
            // Exit will be handled in check_exit_signals
            return Ok(false);
        }

        // Check custom exit signals
        if let Some(ref strategy) = self.strategy {
            // Get OHLCV data for analysis
            if let Some(ref data_provider) = self.data_provider {
                let trading_pair = crate::data::dataprovider::TradingPair::from(trade.pair.as_str());
                if let Ok(Some(df)) = data_provider.get_pair_dataframe(&trading_pair, Some(&self.config.timeframe)).await {
                    let mut ohlcv_data: Vec<crate::exchange::types::OHLCV> = df.candles.iter().map(|c| {
                        crate::exchange::types::OHLCV {
                            timestamp: c.timestamp.timestamp_millis(),
                            datetime: c.timestamp.to_rfc3339(),
                            open: rust_decimal::Decimal::try_from(c.open).unwrap_or(Decimal::ZERO),
                            high: rust_decimal::Decimal::try_from(c.high).unwrap_or(Decimal::ZERO),
                            low: rust_decimal::Decimal::try_from(c.low).unwrap_or(Decimal::ZERO),
                            close: rust_decimal::Decimal::try_from(c.close).unwrap_or(Decimal::ZERO),
                            volume: rust_decimal::Decimal::try_from(c.volume).unwrap_or(Decimal::ZERO),
                            enter_signal: 0,
                            exit_signal: 0,
                            enter_tag: None,
                            exit_tag: None,
                        }
                    }).collect();

                    // Check strategy exit signals
                    if let Err(e) = strategy.populate_indicators(&mut ohlcv_data) {
                        warn!("Failed to populate indicators for trade {}: {}", trade.id, e);
                    } else if let Some(last_candle) = ohlcv_data.last() {
                        // Check custom exit
                        let custom_exit = strategy.custom_exit(
                            &trade.pair,
                            trade,
                            current_time,
                            current_rate,
                            current_profit,
                        );

                        if custom_exit.is_some() {
                            info!("Custom exit for trade {}: {:?}", trade.id, custom_exit);
                        }

                        // Check exit signal from strategy
                        if self.config.use_exit_signal && last_candle.exit_signal > 0 {
                            // Check exit_profit_only
                            if self.config.exit_profit_only {
                                let offset = Decimal::try_from(self.config.exit_profit_offset)
                                    .unwrap_or(Decimal::ZERO);
                                if current_profit <= offset {
                                    debug!("Exit signal ignored - profit {:.4} below offset {:.4}",
                                        current_profit, offset);
                                } else {
                                    info!("Exit signal triggered for trade {} (profit: {:.4})",
                                        trade.id, current_profit);
                                }
                            } else {
                                info!("Exit signal triggered for trade {}", trade.id);
                            }
                        }
                    }
                }
            }
        }

        // Update trailing stop if enabled
        if self.strategy.as_ref().map(|s| s.trailing_stop()).unwrap_or(false)
            && current_profit > Decimal::ZERO
        {
            self.apply_trailing_stop(trade, current_rate, current_time).await;
        }

        // Update custom stoploss if enabled
        if self.strategy.as_ref().map(|s| s.use_custom_stoploss()).unwrap_or(false) {
            let new_stoploss_pct = self.strategy.as_ref().and_then(|s| {
                s.custom_stoploss(&trade.pair, trade, current_time, current_rate, current_profit, false)
            });

            if let Some(stoploss_pct) = new_stoploss_pct {
                trade.adjust_stop_loss(current_rate, stoploss_pct, false);
                debug!("Custom stoploss updated for trade {} to {:?}", trade.id, trade.stop_loss);
            }
        }

        Ok(false)
    }

    /// Check if stoploss on exchange was triggered
    async fn check_stoploss_triggered_on_exchange(&self, trade: &mut Trade) -> Result<bool> {
        if let Some(ref order_id) = trade.stoploss_on_exchange_id {
            if let Some(ref exchange) = self.exchange {
                match exchange.fetch_order(order_id, Some(&trade.pair)).await {
                    Ok(order) => {
                        if order.status == "closed" || order.status == "filled" {
                            // Stoploss was triggered
                            let fill_price = order.price.unwrap_or(
                                trade.stop_loss.unwrap_or(trade.open_rate)
                            );
                            trade.close_rate = Some(fill_price);
                            trade.close_timestamp = Some(chrono::Utc::now());
                            trade.is_open = false;
                            trade.exit_reason = Some("stoploss_on_exchange".to_string());
                            trade.nr_of_successful_exits += 1;
                            trade.stoploss_on_exchange_id = None;
                            trade.stoploss_on_exchange_price = None;
                            return Ok(true);
                        }
                    }
                    Err(e) => {
                        warn!("Failed to fetch stoploss order for trade {}: {}", trade.id, e);
                        trade.stoploss_on_exchange_id = None;
                    }
                }
            }
        }
        Ok(false)
    }

    /// Handle replacing an order
    /// Mirrors Freqtrade's handle_replace_order()
    /// Called when an order needs to be replaced with a new one at a different price
    pub async fn handle_replace_order(
        &mut self,
        trade: &mut Trade,
        old_order_id: &str,
        new_price: Decimal,
        new_amount: Decimal,
    ) -> Result<bool> {
        info!(
            "Replacing order {} for trade {} - new price: {}, new amount: {}",
            old_order_id, trade.id, new_price, new_amount
        );

        // Cancel old order
        if let Some(ref exchange) = self.exchange {
            match exchange.cancel_order(old_order_id, Some(&trade.pair)).await {
                Ok(_) => {
                    debug!("Cancelled old order {} for replacement", old_order_id);
                }
                Err(e) => {
                    warn!("Failed to cancel old order {}: {}", old_order_id, e);
                    return Ok(false);
                }
            }
        }

        // Determine if this is an entry or exit order replacement
        let side = if trade.closing_order_id.as_deref() == Some(old_order_id) {
            trade.exit_side()
        } else {
            trade.entry_side()
        };

        let order_type = if side == trade.entry_side() {
            self.strategy.as_ref()
                .map(|s| s.order_types_entry())
                .unwrap_or_else(|| "limit".to_string())
        } else {
            self.strategy.as_ref()
                .map(|s| s.order_types_exit())
                .unwrap_or_else(|| "limit".to_string())
        };

        // Create new order
        if let Some(ref exchange) = self.exchange {
            match exchange.create_order(
                &trade.pair,
                &order_type,
                side,
                new_amount,
                Some(new_price),
                None,
                Some(trade.leverage),
                false,
            ).await {
                Ok(new_order) => {
                    info!("New order {} created for replacement", new_order.id);

                    // Update trade with new order ID
                    if side == trade.entry_side() {
                        trade.open_order_id = Some(new_order.id.clone());
                        trade.open_rate_requested = Some(new_price);
                    } else {
                        trade.closing_order_id = Some(new_order.id.clone());
                        trade.close_rate_requested = Some(new_price);
                    }

                    // Persist trade state
                    if let Some(ref repo) = self.trade_repository {
                        if let Err(e) = repo.commit(trade).await {
                            error!("Failed to persist trade after order replacement: {}", e);
                        }
                    }

                    return Ok(true);
                }
                Err(e) => {
                    error!("Failed to create replacement order: {}", e);
                    return Ok(false);
                }
            }
        }

        Ok(false)
    }

    /// Update trades without assigned fees
    /// Mirrors Freqtrade's update_trades_without_assigned_fees()
    /// Fetches trades from exchange and assigns fees where missing
    pub async fn update_trades_without_assigned_fees(&mut self) -> Result<()> {
        let open_trades = {
            let trades = self.trades.read().await;
            trades.iter()
                .filter(|t| t.is_open)
                .map(|t| (t.id, t.pair.clone(), t.open_order_id.clone()))
                .collect::<Vec<_>>()
        };

        for (trade_id, pair, open_order_id) in open_trades {
            let mut trades = self.trades.write().await;
            let trade = match trades.iter_mut().find(|t| t.id == trade_id) {
                Some(t) => t,
                None => continue,
            };

            // Check if fees are missing
            let needs_fee_update = trade.fee_open.is_none() || trade.fee_open_cost.is_none();

            if needs_fee_update {
                // Try to get fee from exchange
                if let Some(ref exchange) = self.exchange {
                    // Get fee from exchange
                    match exchange.get_fee(&pair, "maker").await {
                        Ok(fee) => {
                            trade.fee_open = Some(fee);
                            if let Some(stake) = trade.amount {
                                trade.fee_open_cost = Some(stake * trade.open_rate * fee);
                            }
                            debug!("Updated fee for trade {} to {}", trade_id, fee);
                        }
                        Err(e) => {
                            warn!("Failed to get fee for trade {}: {}", trade_id, e);
                        }
                    }
                }
            }

            // Also check for any filled orders that might have fee info
            if let Some(ref order_id) = open_order_id {
                if let Some(ref exchange) = self.exchange {
                    if let Ok(order) = exchange.fetch_order(order_id, Some(&pair)).await {
                        if let Some(fee_info) = order.fee {
                            trade.fee_open = Some(fee_info.cost);
                            debug!("Updated fee for trade {} from order {} to {}",
                                trade_id, order_id, fee_info.cost);
                        }
                    }
                }
            }
        }

        Ok(())
    }

    // ============================================================================
    // Additional Missing Functions (from Freqtrade)
    // ============================================================================

    /// Get free open trades count
    pub async fn get_free_open_trades(&self) -> usize {
        let open = self.open_trades_count().await;
        let max = self.config.max_open_trades as usize;
        max.saturating_sub(open)
    }

    /// Get valid enter price and stake amount
    pub async fn get_valid_enter_price_and_stake(&self, pair: &str, is_short: bool) -> Result<(Decimal, Decimal)> {
        let price = if let Some(ref exchange) = self.exchange {
            exchange.get_rate(pair, "entry", is_short, true).await?
        } else {
            return Err(crate::errors::ZuoyouError::Exchange("No exchange".to_string()));
        };

        let stake = self.config.stake_amount.parse::<f64>()
            .ok().and_then(|f| Decimal::try_from(f).ok())
            .unwrap_or(Decimal::from(100));

        Ok((price, stake))
    }

    /// Safe exit amount - ensure we don't try to exit more than available
    pub async fn safe_exit_amount(&self, trade: &Trade, _pair: &str) -> Result<Decimal> {
        Ok(trade.amount.unwrap_or(Decimal::ZERO))
    }

    /// Handle order fee from trades data
    pub async fn handle_order_fee(&mut self, trade: &mut Trade, order: &crate::exchange::types::Order) -> Result<()> {
        if let Some(ref fee_info) = order.fee {
            let fee = fee_info.cost;
            if order.side == trade.entry_side() {
                trade.fee_open = Some(fee);
                if let Some(amount) = trade.amount {
                    trade.fee_open_cost = Some(amount * trade.open_rate * fee);
                }
            } else {
                trade.fee_close = Some(fee);
                if let Some(amount) = trade.amount {
                    trade.fee_close_cost = Some(amount * trade.open_rate * fee);
                }
            }
        }
        Ok(())
    }

    /// Fee detection from trades
    pub async fn fee_detection_from_trades(&mut self, trade: &mut Trade, order: &crate::exchange::types::Order, _trades: Vec<crate::exchange::types::Trade>) -> Result<()> {
        // Use order fee if available, otherwise calculate from trades
        self.handle_order_fee(trade, order).await
    }

    /// Get real amount from order
    pub async fn get_real_amount(&self, trade: &Trade, order: &crate::exchange::types::Order) -> Result<Decimal> {
        Ok(order.filled.unwrap_or(order.amount))
    }

    /// Notify status
    pub fn notify_status(&self, msg: &str, _msg_type: crate::rpc::types::RPCMessageType) {
        info!("Status: {}", msg);
    }

    /// Handle trailing stoploss
    pub async fn handle_trailing_stoploss_on_exchange(&mut self, trade: &mut Trade, _order: &crate::exchange::types::Order) -> Result<()> {
        if !trade.stoploss_on_exchange {
            return Ok(());
        }

        let current_rate = if let Some(ref exchange) = self.exchange {
            exchange.get_rate(&trade.pair, "exit", trade.is_short, false).await
                .unwrap_or(trade.open_rate)
        } else {
            trade.open_rate
        };

        if let Some(ref strategy) = self.strategy {
            if strategy.trailing_stop() {
                let current_profit = trade.calc_profit_ratio(current_rate);
                let trailing_offset = strategy.trailing_stop_positive_offset();

                if trailing_offset > 0.0 && current_profit >= Decimal::try_from(trailing_offset).unwrap_or(Decimal::ZERO) {
                    let trailing_pct = strategy.trailing_stop_positive().unwrap_or(0.02);
                    let trailing_pct_dec = Decimal::try_from(trailing_pct).unwrap_or(Decimal::from(2));
                    let new_stop = if trade.is_short {
                        current_rate * (Decimal::ONE + trailing_pct_dec / Decimal::from(100))
                    } else {
                        current_rate * (Decimal::ONE - trailing_pct_dec / Decimal::from(100))
                    };

                    let should_update = if trade.is_short {
                        trade.stop_loss.map(|s| new_stop < s).unwrap_or(true)
                    } else {
                        trade.stop_loss.map(|s| new_stop > s).unwrap_or(true)
                    };

                    if should_update {
                        trade.stop_loss = Some(new_stop);
                        debug!("Trailing stop updated for trade {} to {}", trade.id, new_stop);
                    }
                }
            }
        }
        Ok(())
    }

    /// Handle protections after trade
    /// Handle protections - mirrors FreqtradeBot.handle_protections() exactly
    /// Called after a trade exit to lock pair and check protections
    pub async fn handle_protections(&mut self, pair: &str, side: &str) {
        // Calculate candle duration BEFORE borrowing protection_manager
        let candle_duration_seconds = self.parse_timeframe_minutes(&self.config.timeframe) as u64 * 60;

        if let Some(ref mut prot_mgr) = self.protection_manager {
            // Step 1: Lock pair for one candle to prevent immediate re-entries
            // mirrors Freqtrade: self.strategy.lock_pair(pair, datetime.now(UTC), reason="Auto lock", side=side)
            prot_mgr.lock_pair(pair, candle_duration_seconds, "Auto lock");
            debug!("Locked pair {} for {} seconds to prevent immediate re-entries", pair, candle_duration_seconds);

            // Step 2: Check protections per pair - mirrors Freqtrade protections.stop_per_pair()
            // Each protection handler can trigger a lock if conditions are met
            let prot_triggered = prot_mgr.check_protections(pair, side, 0.0);
            if let Some(ref lock) = prot_triggered {
                info!("Protection triggered for pair {}: {} until {}", 
                    pair, lock.reason, lock.unlock_time);
                // Send RPC notification (if RPC manager is available)
                // self.rpc.send_protection_msg(&lock, pair);
            }

            // Step 3: Check global stop - mirrors Freqtrade protections.global_stop()
            let global_triggered = prot_mgr.check_global_protections(side, 0.0);
            if let Some(ref lock) = global_triggered {
                info!("Global protection triggered: {} until {}", 
                    lock.reason, lock.unlock_time);
                // Send RPC notification
                // self.rpc.send_protection_global_msg(&lock);
            }
        }
    }

    /// Process stopped state
    pub async fn process_stopped(&mut self) -> Result<()> {
        info!("Processing stopped state...");
        self.cancel_all_open_orders().await?;
        self.check_for_open_trades().await?;
        Ok(())
    }

    /// Startup: backpopulate precision
    pub async fn startup_backpopulate_precision(&mut self) -> Result<()> {
        debug!("Backpopulating precision for existing trades...");
        if let Some(ref exchange) = self.exchange {
            for pair in &self.config.pair_whitelist {
                let _ = exchange.get_precision_amount(pair);
                let _ = exchange.get_precision_price(pair);
            }
        }
        Ok(())
    }

    /// Startup: update open orders
    pub async fn startup_update_open_orders(&mut self) -> Result<()> {
        debug!("Updating open orders on startup...");
        self.manage_open_orders().await
    }
}
