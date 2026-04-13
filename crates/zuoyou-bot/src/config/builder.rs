use crate::config::types::{Config, ExchangeConfig, ApiServerConfig, InternalsConfig, PairListConfig};
use crate::errors::{ZuoyouError, Result};
use std::path::Path;
use std::collections::HashMap;

/// Configuration builder
pub struct ConfigBuilder {
    config: Config,
}

impl ConfigBuilder {
    pub fn new() -> Self {
        Self {
            config: Config {
                strategy: "SampleStrategy".to_string(),
                strategy_path: None,
                recursive_strategy_search: false,
                exchange: ExchangeConfig {
                    name: "binance".to_string(),
                    key: None,
                    secret: None,
                    password: None,
                    sandbox: false,
                    ccxt_rate_limit: true,
                    ccxt_config: HashMap::new(),
                    ccxt_sync_config: HashMap::new(),
                    ccxt_async_config: HashMap::new(),
                    pair_whitelist: vec![],
                    pair_blacklist: vec![],
                },
                trading_mode: crate::enums::TradingMode::SPOT,
                margin_mode: crate::enums::MarginMode::NONE,
                dry_run: true,
                dry_run_wallet: 1000.0,
                db_url: "sqlite:///tradesv3.sqlite".to_string(),
                stake_amount: "unlimited".to_string(),
                stake_currency: "USDT".to_string(),
                max_open_trades: 3,
                timeframe: "5m".to_string(),
                stoploss: None,
                roi: None,
                trailing_stop: false,
                trailing_stop_positive: None,
                trailing_stop_positive_offset: None,
                trailing_only_offset_is_reached: false,
                minimal_roi: None,
                use_sell_signal: true,
                sell_profit_only: false,
                sell_profit_offset: None,
                ignore_roi_if_buy_signal: false,
                api_server: None,
                blacklist: vec![],
                whitelist: vec![],
                pairlists: None,
                protections: None,
                fiat_display_currency: "USD".to_string(),
                datadir: None,
                user_data_dir: None,
                internals: InternalsConfig::default(),
                initial_state: None,
                logfile: None,
                verbosity: 0,
                runmode: crate::enums::RunMode::OTHER,
                unfilledtimeout: crate::config::types::UnfilledTimeoutConfig::default(),
                cancel_open_orders_on_exit: false,
                position_stacking: false,
                telegram: None,
                entry_pricing: None,
                exit_pricing: None,
                order_types: None,
                order_time_in_force: None,
                edge: None,
                orderflow: None,
                freqai: None,
                external_message_consumer: None,
                disable_dataframe_checks: false,
                startup_candle_count: 0,
                process_only_new_candles: true,
                use_exit_signal: true,
                exit_profit_only: false,
                exit_profit_offset: 0.0,
                ignore_roi_if_entry_signal: false,
                ignore_buying_expired_candle_after: 0,
                fee: None,
                candle_type_def: crate::enums::CandleType::SPOT,
                pair_whitelist: vec![],
                pair_blacklist: vec![],
                dataformat_ohlcv: "json".to_string(),
                dataformat_trades: "json".to_string(),
            },
        }
    }

    pub fn from_file(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = if path.extension().and_then(|s| s.to_str()) == Some("yaml") 
            || path.extension().and_then(|s| s.to_str()) == Some("yml") {
            serde_yaml::from_str(&content).map_err(|e| ZuoyouError::Configuration(e.to_string()))?
        } else {
            serde_json::from_str(&content)?
        };
        Ok(Self { config })
    }

    pub fn strategy(mut self, strategy: &str) -> Self {
        self.config.strategy = strategy.to_string();
        self
    }

    pub fn exchange(mut self, name: &str) -> Self {
        self.config.exchange.name = name.to_string();
        self
    }

    pub fn exchange_credentials(mut self, key: &str, secret: &str) -> Self {
        self.config.exchange.key = Some(key.to_string());
        self.config.exchange.secret = Some(secret.to_string());
        self
    }

    pub fn dry_run(mut self, enabled: bool) -> Self {
        self.config.dry_run = enabled;
        self
    }

    pub fn dry_run_wallet(mut self, amount: f64) -> Self {
        self.config.dry_run_wallet = amount;
        self
    }

    pub fn db_url(mut self, url: &str) -> Self {
        self.config.db_url = url.to_string();
        self
    }

    pub fn stake_amount(mut self, amount: &str) -> Self {
        self.config.stake_amount = amount.to_string();
        self
    }

    pub fn max_open_trades(mut self, max: i32) -> Self {
        self.config.max_open_trades = max;
        self
    }

    pub fn timeframe(mut self, timeframe: &str) -> Self {
        self.config.timeframe = timeframe.to_string();
        self
    }

    pub fn stoploss(mut self, stoploss: f64) -> Self {
        self.config.stoploss = Some(stoploss);
        self
    }

    pub fn api_server(mut self, config: ApiServerConfig) -> Self {
        self.config.api_server = Some(config);
        self
    }

    pub fn whitelist(mut self, pairs: Vec<String>) -> Self {
        self.config.whitelist = pairs;
        self
    }

    pub fn blacklist(mut self, pairs: Vec<String>) -> Self {
        self.config.blacklist = pairs;
        self
    }

    pub fn pairlists(mut self, pairlists: Vec<PairListConfig>) -> Self {
        self.config.pairlists = Some(pairlists);
        self
    }

    /// Apply environment variable overrides
    pub fn apply_env(mut self) -> Self {
        crate::config::env::EnvLoader::load_from_env(&mut self.config);
        self
    }

    pub fn build(self) -> Config {
        self.config
    }
}

impl Default for ConfigBuilder {
    fn default() -> Self {
        Self::new()
    }
}
