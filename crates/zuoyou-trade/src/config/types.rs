use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub strategy: String,
    pub strategy_path: Option<String>,
    pub recursive_strategy_search: bool,
    pub exchange: ExchangeConfig,
    pub trading_mode: crate::enums::TradingMode,
    pub margin_mode: crate::enums::MarginMode,
    pub dry_run: bool,
    pub dry_run_wallet: f64,
    pub db_url: String,
    pub stake_amount: String,
    pub stake_currency: String,
    pub max_open_trades: i32,
    pub timeframe: String,
    pub stoploss: Option<f64>,
    pub roi: Option<HashMap<String, f64>>,
    pub trailing_stop: bool,
    pub trailing_stop_positive: Option<f64>,
    pub trailing_stop_positive_offset: Option<f64>,
    pub trailing_only_offset_is_reached: bool,
    pub minimal_roi: Option<HashMap<String, f64>>,
    pub use_sell_signal: bool,
    pub sell_profit_only: bool,
    pub sell_profit_offset: Option<f64>,
    pub ignore_roi_if_buy_signal: bool,
    pub api_server: Option<ApiServerConfig>,
    pub blacklist: Vec<String>,
    pub whitelist: Vec<String>,
    pub pairlists: Option<Vec<PairListConfig>>,
    pub protections: Option<Vec<ProtectionConfig>>,
    pub fiat_display_currency: String,
    pub datadir: Option<String>,
    pub user_data_dir: Option<String>,
    pub internals: InternalsConfig,
    pub initial_state: Option<String>,
    pub logfile: Option<String>,
    pub verbosity: i32,
    pub runmode: crate::enums::RunMode,
    #[serde(skip)]
    pub unfilledtimeout: UnfilledTimeoutConfig,
    pub cancel_open_orders_on_exit: bool,
    pub position_stacking: bool,
    pub telegram: Option<TelegramConfig>,
    pub entry_pricing: Option<PricingConfig>,
    pub exit_pricing: Option<PricingConfig>,
    pub order_types: Option<OrderTypesConfig>,
    pub order_time_in_force: Option<TimeInForceConfig>,
    pub edge: Option<EdgeConfig>,
    pub orderflow: Option<OrderflowConfig>,
    pub freqai: Option<FreqAIConfig>,
    pub external_message_consumer: Option<ExternalMessageConsumerConfig>,
    pub disable_dataframe_checks: bool,
    pub startup_candle_count: i32,
    pub process_only_new_candles: bool,
    pub use_exit_signal: bool,
    pub exit_profit_only: bool,
    pub exit_profit_offset: f64,
    pub ignore_roi_if_entry_signal: bool,
    pub ignore_buying_expired_candle_after: i32,
    pub fee: Option<f64>,
    pub candle_type_def: crate::enums::CandleType,
    pub pair_whitelist: Vec<String>,
    pub pair_blacklist: Vec<String>,
    pub dataformat_ohlcv: String,
    pub dataformat_trades: String,
}

/// Unfilled timeout configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnfilledTimeoutConfig {
    pub entry: Option<u64>,
    pub exit: Option<u64>,
    pub exit_timeout_count: Option<i32>,
    pub unit: Option<String>,
}

impl Default for UnfilledTimeoutConfig {
    fn default() -> Self {
        Self {
            entry: Some(600), // 10 minutes default
            exit: Some(600),
            exit_timeout_count: Some(0),
            unit: Some("seconds".to_string()),
        }
    }
}

/// Protection configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtectionConfig {
    pub method: String,
    #[serde(flatten)]
    pub params: HashMap<String, serde_json::Value>,
}

/// Telegram configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelegramConfig {
    pub enabled: bool,
    pub token: String,
    pub chat_id: String,
    pub notification_settings: Option<serde_json::Value>,
}

/// Pricing configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingConfig {
    pub price_side: String,
    pub use_order_book: bool,
    pub order_book_top: usize,
    pub order_book_min: Option<usize>,
    pub order_book_max: Option<usize>,
    pub price_last_balance: Option<f64>,
    pub check_depth_of_market: Option<serde_json::Value>,
}

/// Order types configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderTypesConfig {
    pub entry: String,
    pub exit: String,
    pub emergency_exit: Option<String>,
    pub force_exit: Option<String>,
    pub force_entry: Option<String>,
    pub stoploss: Option<String>,
    pub stoploss_on_exchange: Option<bool>,
    pub stoploss_on_exchange_interval: Option<u64>,
}

/// Time in force configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeInForceConfig {
    pub entry: String,
    pub exit: String,
}

/// Exchange configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExchangeConfig {
    pub name: String,
    pub key: Option<String>,
    pub secret: Option<String>,
    pub password: Option<String>,
    pub sandbox: bool,
    pub ccxt_rate_limit: bool,
    pub ccxt_config: HashMap<String, serde_json::Value>,
    pub ccxt_sync_config: HashMap<String, serde_json::Value>,
    pub ccxt_async_config: HashMap<String, serde_json::Value>,
    pub pair_whitelist: Vec<String>,
    pub pair_blacklist: Vec<String>,
}

/// API Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiServerConfig {
    pub enabled: bool,
    pub listen_ip_address: String,
    pub listen_port: u16,
    pub verbosity: String,
    pub enable_openapi: bool,
    pub jwt_secret_key: String,
    pub cors_origins: Vec<String>,
    pub username: String,
    pub password: String,
    pub ws_token: Option<String>,
}

/// Internals configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InternalsConfig {
    pub process_throttle_secs: u64,
    pub heartbeat_interval: u64,
    pub timeframe_offset_secs: i64,
}

impl Default for InternalsConfig {
    fn default() -> Self {
        Self {
            process_throttle_secs: 5,
            heartbeat_interval: 60,
            timeframe_offset_secs: 0,
        }
    }
}

/// PairList configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairListConfig {
    pub method: String,
    #[serde(flatten)]
    pub params: HashMap<String, serde_json::Value>,
}

/// Edge configuration (deprecated but kept for compatibility)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EdgeConfig {
    pub enabled: bool,
    pub process_throttle_secs: u64,
    pub calculate_since_number_of_days: i32,
    pub allowed_risk: f64,
    pub stoploss_range_min: f64,
    pub stoploss_range_max: f64,
    pub stoploss_range_step: f64,
    pub minimum_winrate: f64,
    pub minimum_expectancy: f64,
    pub min_trade_number: i32,
    pub max_trade_duration_minute: i64,
    pub remove_pumps: bool,
}

/// Orderflow configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderflowConfig {
    pub enabled: bool,
    pub scale: i32,
    pub stacked_imbalance_range: i32,
    pub imbalances_only: bool,
    pub imbalance_ratio: f64,
    pub stacked_imbalances: bool,
    pub stop_the_stack: bool,
    pub total_imbalance_range: i32,
}

/// FreqAI configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FreqAIConfig {
    pub enabled: bool,
    pub identifier: String,
    pub train_period_days: i32,
    pub backtest_period_days: i32,
    pub live_retrain_hours: f64,
    pub expiration_hours: f64,
    pub feature_parameters: HashMap<String, serde_json::Value>,
    pub data_split_parameters: HashMap<String, serde_json::Value>,
    pub model_training_parameters: HashMap<String, serde_json::Value>,
}

/// External message consumer configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalMessageConsumerConfig {
    pub enabled: bool,
    pub producers: Vec<ProducerConfig>,
}

/// Producer configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProducerConfig {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub secure: bool,
    pub ws_token: String,
}
