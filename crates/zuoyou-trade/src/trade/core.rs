use crate::config::Config;
use crate::errors::Result;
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
use tokio::sync::RwLock;
use tracing::{info, debug, error, warn};
use chrono::{DateTime, Utc};

/// Main trading bot
pub struct ZuoyouTrade {
    pub config: Config,
    pub state: BotState,
    exchange: Option<CcxtAdapter>,
    strategy: Option<Box<dyn IStrategy>>,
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
}

impl ZuoyouTrade {
    pub fn new(config: Config) -> Result<Self> {
        info!("Initializing ZuoyouTrade...");
        
        let exchange_config = config.exchange.clone();
        let exchange = CcxtAdapter::from_name(exchange_config)?;
        
        // Load strategy
        let strategy = StrategyResolver::load_strategy(&config.strategy)?;
        info!("Strategy loaded: {}", strategy.name());
        
        // Initialize message queue
        let message_queue = Arc::new(MessageQueue::new(1000)); // Max 1000 messages
        
        Ok(Self {
            config,
            state: BotState::new(),
            exchange: Some(exchange),
            strategy: Some(strategy),
            trades: Arc::new(RwLock::new(Vec::new())),
            message_queue,
            message_processor: None,
            informative_manager: None,
            data_provider: None,
            executor: None,
            protection_manager: Some(ProtectionManager::new()),
            order_manager: None,
            trade_repository: None,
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
        // TODO: Initialize executor with proper wallets
        // This requires Wallets to be properly implemented
        warn!("OrderExecutor initialization deferred - wallets not yet implemented");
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
        // TODO: Implement pairlist refresh
        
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
        
        // 10. Process message queue
        // TODO: Implement rpc.process_msg_queue()
        
        debug!("Iteration completed");
        Ok(())
    }
    
    /// Check for entry signals - mirrors FreqtradeBot.enter_positions()
    async fn check_entry_signals(&mut self) -> Result<()> {
        let pairs = self.config.whitelist.clone();
        let _current_time = chrono::Utc::now();
        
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
        let trades_to_exit = {
            let trades = self.trades.read().await;
            trades.iter()
                .filter(|t| t.is_open)
                .map(|t| (t.id, t.pair.clone()))
                .collect::<Vec<_>>()
        };
        
        for (trade_id, pair) in trades_to_exit {
            let mut trades = self.trades.write().await;
            if let Some(trade) = trades.iter_mut().find(|t| t.id == trade_id && t.is_open) {
                // Get current price
                let current_rate = if let Some(ref data_provider) = self.data_provider {
                    match data_provider.get_current_price(&pair).await {
                        Ok(price) => Decimal::try_from(price).unwrap_or(trade.open_rate),
                        Err(_) => trade.open_rate,
                    }
                } else {
                    trade.open_rate
                };
                
                let current_time = chrono::Utc::now();
                let current_profit = trade.calc_profit_ratio(current_rate);
                
                // Check strategy exit signals
                if let Some(ref strategy) = self.strategy {
                    // Get OHLCV data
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
                                    enter_signal: 0,
                                    exit_signal: 0,
                                    enter_tag: None,
                                    exit_tag: None,
                                }
                            }).collect();
                            
                            if let Err(e) = strategy.populate_indicators(&mut ohlcv_data) {
                                warn!("Failed to populate indicators for exit {}: {}", pair, e);
                            } else if let Some(last_candle) = ohlcv_data.last() {
                                if last_candle.exit_signal > 0 {
                                    info!("Exit signal detected for {}", pair);
                                    // TODO: Call executor.execute_exit()
                                }
                            }
                        }
                    }
                    
                    // Check custom exit
                    let custom_exit_reason = strategy.custom_exit(
                        &pair,
                        trade,
                        current_time,
                        current_rate,
                        current_profit,
                    );
                    
                    if let Some(exit_reason) = custom_exit_reason {
                        info!("Custom exit triggered for {}: {}", pair, exit_reason);
                        // TODO: Call executor.execute_exit()
                    }
                }
                
                // Check if stoploss hit
                if let Some(stop_loss) = trade.stop_loss {
                    if !trade.is_short && current_rate <= stop_loss {
                        info!("Stoploss hit for {} at {}", pair, current_rate);
                        // TODO: Call executor.execute_exit()
                    } else if trade.is_short && current_rate >= stop_loss {
                        info!("Stoploss hit for {} (short) at {}", pair, current_rate);
                        // TODO: Call executor.execute_exit()
                    }
                }
            }
        }
        
        Ok(())
    }
    
    /// Update stop losses - mirrors Freqtrade's stoploss handling
    async fn update_stoplosses(&mut self) -> Result<()> {
        let current_time = chrono::Utc::now();
        let mut trades = self.trades.write().await;
        
        for trade in trades.iter_mut().filter(|t| t.is_open) {
            // TODO: Fetch current price from exchange
            let current_rate = trade.open_rate; // Placeholder
            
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
    
    /// Apply trailing stop logic
    async fn apply_trailing_stop(
        &self,
        trade: &mut Trade,
        current_rate: Decimal,
        _current_time: chrono::DateTime<chrono::Utc>,
    ) {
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
        if trade.is_short {
            // For short: stoploss is above entry
            let new_stop = current_rate * (Decimal::ONE + Decimal::try_from(trailing_stop_pct).unwrap_or(Decimal::ZERO));
            
            // Only move stoploss down (more profitable for shorts)
            if let Some(current_stop) = trade.stop_loss {
                if new_stop < current_stop {
                    trade.stop_loss = Some(new_stop);
                    debug!("Trailing stop updated for {} (short) to {}", trade.pair, new_stop);
                }
            } else {
                trade.stop_loss = Some(new_stop);
            }
        } else {
            // For long: stoploss is below entry
            let new_stop = current_rate * (Decimal::ONE - Decimal::try_from(trailing_stop_pct).unwrap_or(Decimal::ZERO));
            
            // Only move stoploss up (more profitable for longs)
            if let Some(current_stop) = trade.stop_loss {
                if new_stop > current_stop {
                    trade.stop_loss = Some(new_stop);
                    debug!("Trailing stop updated for {} (long) to {}", trade.pair, new_stop);
                }
            } else {
                trade.stop_loss = Some(new_stop);
            }
        }
    }
    
    /// Check ROI targets - mirrors Freqtrade's ROI checking
    async fn check_roi(&mut self) -> Result<()> {
        let current_time = chrono::Utc::now();
        let trades_to_exit = {
            let trades = self.trades.read().await;
            trades.iter()
                .filter(|t| t.is_open)
                .map(|t| (t.id, t.pair.clone()))
                .collect::<Vec<_>>()
        };
        
        for (trade_id, _pair) in trades_to_exit {
            let mut trades = self.trades.write().await;
            if let Some(trade) = trades.iter_mut().find(|t| t.id == trade_id && t.is_open) {
                // TODO: Fetch current price
                let current_rate = trade.open_rate; // Placeholder
                let current_profit = trade.calc_profit_ratio(current_rate);
                let trade_duration = trade.get_duration_minutes(current_time);
                
                // Check custom ROI first
                if self.strategy.as_ref().map(|s| s.use_custom_roi()).unwrap_or(false)
                    && let Some(strategy) = self.strategy.as_ref() {
                        let custom_roi_threshold = strategy.custom_roi(
                            &trade.pair,
                            trade,
                            current_time,
                            trade_duration,
                            trade.entry_tag.as_deref(),
                            if trade.is_short { "short" } else { "long" },
                        );
                        
                        if let Some(roi_threshold) = custom_roi_threshold
                            && current_profit >= Decimal::try_from(roi_threshold).unwrap_or(Decimal::ZERO) {
                                info!("Custom ROI reached for {} - profit: {} >= threshold: {}", 
                                     trade.pair, current_profit, roi_threshold);
                                // TODO: Trigger exit
                                continue;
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
                            // TODO: Trigger exit
                        }
                }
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
            // TODO: Fetch liquidation price from exchange
            // For now, calculate approximate liquidation price
            // Liquidation occurs when margin is exhausted
            
            let leverage = trade.leverage;
            if leverage > Decimal::ZERO {
                // Approximate liquidation: entry_price * (1 - 1/leverage) for long
                // or entry_price * (1 + 1/leverage) for short
                let liq_threshold = Decimal::ONE / leverage;
                
                let liquidation_price = if trade.is_short {
                    trade.open_rate * (Decimal::ONE + liq_threshold)
                } else {
                    trade.open_rate * (Decimal::ONE - liq_threshold)
                };
                
                trade.liquidation_price = Some(liquidation_price);
                debug!("Updated liquidation price for {} to {}", trade.pair, liquidation_price);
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
            // TODO: Fetch actual funding rate from exchange
            // For now, use a placeholder or fetch from exchange API
            
            // Funding fee = amount * funding_rate * hours_held
            // Funding rates are typically updated every 8 hours
            
            if let Some(last_funding_time) = trade.funding_fee {
                let hours_since_last_funding = current_time.timestamp() as f64 / 3600.0 
                    - last_funding_time.timestamp() as f64 / 3600.0;
                
                if hours_since_last_funding >= 8.0 {
                    // TODO: Fetch actual funding rate
                    let funding_rate = Decimal::ZERO; // Placeholder
                    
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
            // TODO: Implement check_and_call_adjust_trade_position()
            // This will call the strategy's adjust_trade_position() method
            // and execute entry/exit based on the returned amount
            
            debug!("Processing position adjustment for trade {}", trade_id);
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
                let canceled_count = trade.get_canceled_exit_order_count();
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
    async fn handle_cancel_exit(
        &mut self,
        trade: &mut Trade,
        order: &crate::exchange::types::Order,
        _order_obj: &Order,
        reason: &str,
    ) -> Result<bool> {
        // Cancel the order on exchange
        if let Some(ref mut exchange) = self.exchange {
            match exchange.cancel_order(&order.id, Some(&trade.pair)).await {
                Ok(_) => {
                    info!("Cancelled exit order {} for {} - reason: {}", order.id, trade.pair, reason);
                    
                    // Increment canceled exit order count
                    trade.increment_canceled_exit_order_count();
                    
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
        // Get analyzed dataframe for the pair
        // TODO: Implement DataProvider.get_analyzed_dataframe
        // For now, skip order replacement logic
        let _dataprovider = self.dataprovider();
        
        // Check if there's a new candle
        // TODO: Get latest candle close date from dataprovider
        let latest_candle_close_date: Option<DateTime<Utc>> = None;
        
        if let Some(close_date) = latest_candle_close_date {
            if close_date > order_obj.order_date_utc {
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
                            
                            // Cancel old order
                            if self.handle_cancel_order(order, order_obj, &mut trade.clone(), CANCEL_REASON_REPLACE, true).await? {
                                // Create new order with adjusted price
                                if is_entry {
                                    // Re-execute entry with new price
                                    // TODO: Implement re-entry logic
                                } else {
                                    // Re-execute exit with new price
                                    // TODO: Implement re-exit logic
                                }
                            }
                        }
                        None => {
                            // Cancel order without replacement
                            self.handle_cancel_order(order, order_obj, &mut trade.clone(), CANCEL_REASON_REPLACE, false).await?;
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
            // TODO: Send RPCMessageType::WARNING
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
            // and all positions. More complex calculation required.
            // TODO: Implement cross margin liquidation price calculation
            // This requires access to wallet balances and all open positions
            warn!("Cross margin liquidation price calculation not yet implemented");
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
        
        // Get min/max stake amounts
        // TODO: Get from exchange
        let min_entry_stake = Decimal::from(10); // Placeholder
        let max_entry_stake = Decimal::from(10000); // Placeholder
        let stake_available = Decimal::from(1000); // TODO: Get from wallets
        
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
                    // TODO: Call execute_entry with mode="pos_adjust"
                } else if stake_amount < Decimal::ZERO {
                    // Decrease position (partial exit)
                    let exit_amount = (stake_amount.abs() * trade.amount.unwrap_or(Decimal::ZERO)) / trade.stake_amount;
                    
                    if exit_amount == Decimal::ZERO {
                        info!("Wanted to exit of {} amount, but exit amount is now 0.0", stake_amount);
                        return Ok(());
                    }
                    
                    // TODO: Check minimum exit stake
                    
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
                trade.update_order_fill(order_id, filled, price, order.fee.clone());
                Ok(false)
            }
            "canceled" | "expired" | "rejected" => {
                let filled = order.filled.unwrap_or(Decimal::ZERO);
                if filled > Decimal::ZERO {
                    // Partially filled then cancelled
                    let price = order.price.unwrap_or(order.average.unwrap_or(Decimal::ZERO));
                    trade.update_order_fill(order_id, filled, price, order.fee.clone());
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
    
    /// Execute trade exit
    async fn execute_trade_exit(
        &mut self,
        trade: &Trade,
        price: Decimal,
        exit_type: crate::enums::ExitType,
        _sub_trade_amt: Option<Decimal>,
        _exit_tag: Option<String>,
    ) -> Result<()> {
        // TODO: Implement full exit logic
        info!("Executing {} exit for {} at price {}", exit_type, trade.pair, price);
        Ok(())
    }
    
    /// Helper: Get open trades
    async fn get_open_trades(&self) -> Vec<Trade> {
        let trades = self.trades.read().await;
        trades.iter().filter(|t| t.is_open).cloned().collect()
    }
    
    /// Helper: Get open orders for a trade
    async fn get_open_orders_for_trade(&self, _trade_id: i64) -> Vec<Order> {
        // TODO: Implement order retrieval from database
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
        _trade: &Trade,
        _order_type: &str,
        _reason: &str,
    ) -> Result<()> {
        // TODO: Implement notification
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
        // TODO: Return actual dataprovider
        None
    }
}
