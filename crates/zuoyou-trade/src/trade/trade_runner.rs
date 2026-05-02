/// Phase 4: run_trade() - Full Trading Bot Integration
/// Complete CLI trade command that starts the bot with all components

use crate::config::{Config, ConfigBuilder, apply_config_defaults, validate_config_consistency_extended};
use crate::errors::{Result, ZuoyouError};
use crate::exchange::ccxt_adapter::CcxtAdapter;
use crate::exchange::interface::Exchange;
use crate::exchange::enhanced::EnhancedExchange;
use crate::trade::ZuoyouTrade;
use crate::trade::worker_loop::BotWorker;
use crate::persistence::models::Trade;
use crate::persistence::trade::TradeRepository;
use crate::strategy::StrategyResolver;
use crate::messaging::queue::{MessageQueue, MessageProcessor, ConsoleMessageHandler};
use crate::rpc::manager::RPCManager;
use crate::trade::bot_notifications::BotNotifier;
use crate::wallet::manager::Wallets;
use rust_decimal::Decimal;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, error, warn};

/// Full trading bot runner
pub struct TradeRunner {
    config: Config,
    state: Arc<RwLock<crate::enums::State>>,
    bot: Option<Arc<RwLock<ZuoyouTrade>>>,
    worker: Option<BotWorker>,
    exchange: Option<Arc<dyn Exchange>>,
    trade_repo: Option<TradeRepository>,
    trades: Arc<RwLock<Vec<Trade>>>,
    wallets: Option<Arc<Wallets>>,
    rpc_manager: Option<Arc<RPCManager>>,
    notifier: Option<Arc<BotNotifier>>,
}

impl TradeRunner {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            state: Arc::new(RwLock::new(crate::enums::State::STOPPED)),
            bot: None,
            worker: None,
            exchange: None,
            trade_repo: None,
            trades: Arc::new(RwLock::new(Vec::new())),
            wallets: None,
            rpc_manager: None,
            notifier: None,
        }
    }

    /// Initialize all bot components
    pub async fn initialize(&mut self) -> Result<()> {
        info!("Initializing trading bot...");
        apply_config_defaults(&mut self.config);
        validate_config_consistency_extended(&self.config)?;

        // 1. Initialize exchange
        let ccxt_adapter = CcxtAdapter::from_name(self.config.exchange.clone())?;
        let exchange: Arc<dyn Exchange> = Arc::new(ccxt_adapter);
        self.exchange = Some(exchange.clone());

        // 2. Load strategy
        let strategy = StrategyResolver::load_strategy(&self.config.strategy)?;
        let strategy_arc: Arc<dyn crate::strategy::IStrategy> = Arc::from(strategy);

        // 3. Initialize wallets
        let dry_run_wallet = Decimal::try_from(self.config.dry_run_wallet)
            .unwrap_or(Decimal::from(1000));
        let wallets = if self.config.dry_run {
            Arc::new(Wallets::new_with_dry_run(
                exchange.clone(),
                self.config.stake_currency.clone(),
                dry_run_wallet,
                true,
            ))
        } else {
            Arc::new(Wallets::new(
                exchange.clone(),
                self.config.stake_currency.clone(),
            ))
        };
        self.wallets = Some(wallets.clone());

        // 4. Initialize RPC manager
        let running = Arc::new(RwLock::new(false));
        let rpc_manager = Arc::new(RPCManager::new(
            self.config.clone(),
            self.trades.clone(),
            running,
        )?);
        self.rpc_manager = Some(rpc_manager.clone());

        // 5. Initialize notifier
        let notifier = Arc::new(BotNotifier::new(rpc_manager.clone()));
        self.notifier = Some(notifier.clone());

        // 6. Initialize bot
        let bot = ZuoyouTrade::new(self.config.clone())?;
        let bot_arc = Arc::new(RwLock::new(bot));
        self.bot = Some(bot_arc.clone());

        // 7. Initialize worker
        let worker = BotWorker::new(
            self.config.clone(),
            self.state.clone(),
            strategy_arc.clone(),
            bot_arc.clone(),
        );
        self.worker = Some(worker);

        // 8. Initialize message queue
        let message_queue = Arc::new(MessageQueue::new(1000));
        let mut processor = MessageProcessor::new(message_queue);
        processor.add_handler(Box::new(ConsoleMessageHandler));

        info!("All components initialized successfully");
        Ok(())
    }

    /// Run startup sequence
    pub async fn startup(&mut self) -> Result<()> {
        if let Some(ref notifier) = self.notifier {
            notifier.notify_startup(
                "Unknown",
                self.config.dry_run,
                &self.config.exchange.name,
                self.config.max_open_trades as usize,
                &self.config.stake_amount,
                &self.config.stake_currency,
            ).await;
        }

        if let Some(ref wallets) = self.wallets {
            if let Err(e) = wallets.update().await {
                warn!("Failed to update wallets: {}", e);
            }
        }

        *self.state.write().await = crate::enums::State::RUNNING;
        info!("Bot startup complete");
        Ok(())
    }

    /// Run the main worker loop
    pub async fn run(&mut self) -> Result<()> {
        self.initialize().await?;
        self.startup().await?;

        if let Some(ref mut worker) = self.worker {
            info!("Starting worker loop...");
            worker.run().await?;
        } else {
            return Err(ZuoyouError::TradingBot("Worker not initialized".to_string()));
        }

        info!("Trading bot stopped");
        Ok(())
    }

    /// Set trade repository
    pub fn set_trade_repo(&mut self, repo: TradeRepository) {
        self.trade_repo = Some(repo);
    }
}

/// Main entry point for the trade CLI command
pub async fn run_trade_full(
    config_path: Option<&std::path::Path>,
    strategy: Option<String>,
    strategy_path: Option<std::path::PathBuf>,
    db_url: Option<String>,
    dry_run: bool,
    dry_run_wallet: Option<f64>,
    fee: Option<f64>,
    recursive_strategy_search: bool,
) -> Result<()> {
    info!("🚀 ZuoyouTrade - Starting live trading mode...");

    let mut config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };

    if let Some(s) = strategy {
        config.strategy = s;
    }
    if let Some(sp) = strategy_path {
        config.strategy_path = Some(sp.to_string_lossy().to_string());
    }
    if recursive_strategy_search {
        config.recursive_strategy_search = true;
    }
    if let Some(db) = db_url {
        config.db_url = db;
    }
    if dry_run {
        config.dry_run = true;
    }
    if let Some(w) = dry_run_wallet {
        config.dry_run_wallet = w;
    }
    if let Some(f) = fee {
        config.fee = Some(f);
    }

    let mut runner = TradeRunner::new(config);
    runner.run().await
}
