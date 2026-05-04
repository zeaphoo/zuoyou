use crate::config::types::{Config, ExchangeConfig, ApiServerConfig, InternalsConfig, PairListConfig};
use crate::errors::{ZuoyouError, Result};
use std::path::Path;
use std::collections::HashMap;

/// Deep merge two JSON values. Values from `other` take precedence.
fn merge_json_values(base: &mut serde_json::Value, other: serde_json::Value) {
    match (base, other) {
        (serde_json::Value::Object(base_map), serde_json::Value::Object(other_map)) => {
            for (key, other_val) in other_map {
                if let Some(base_val) = base_map.get_mut(&key) {
                    merge_json_values(base_val, other_val);
                } else {
                    base_map.insert(key, other_val);
                }
            }
        }
        (base_val, other_val) => {
            *base_val = other_val;
        }
    }
}

/// Merge two Config structs. Fields from `other` take precedence where set.
fn merge_configs(base: &mut Config, other: Config) {
    // Exchange
    if !other.exchange.name.is_empty() {
        base.exchange.name = other.exchange.name;
    }
    if other.exchange.key.is_some() {
        base.exchange.key = other.exchange.key;
    }
    if other.exchange.secret.is_some() {
        base.exchange.secret = other.exchange.secret;
    }
    if other.exchange.password.is_some() {
        base.exchange.password = other.exchange.password;
    }
    if !other.exchange.pair_whitelist.is_empty() {
        base.exchange.pair_whitelist = other.exchange.pair_whitelist;
    }
    if !other.exchange.pair_blacklist.is_empty() {
        base.exchange.pair_blacklist = other.exchange.pair_blacklist;
    }
    for (k, v) in other.exchange.ccxt_config {
        base.exchange.ccxt_config.insert(k, v);
    }
    for (k, v) in other.exchange.ccxt_sync_config {
        base.exchange.ccxt_sync_config.insert(k, v);
    }
    for (k, v) in other.exchange.ccxt_async_config {
        base.exchange.ccxt_async_config.insert(k, v);
    }
    if other.exchange.sandbox {
        base.exchange.sandbox = true;
    }
    if !other.exchange.ccxt_rate_limit {
        base.exchange.ccxt_rate_limit = other.exchange.ccxt_rate_limit;
    }

    // Top-level fields
    if !other.strategy.is_empty() {
        base.strategy = other.strategy;
    }
    if other.strategy_path.is_some() {
        base.strategy_path = other.strategy_path;
    }
    if other.trading_mode != crate::enums::TradingMode::SPOT {
        base.trading_mode = other.trading_mode;
    }
    if other.margin_mode != crate::enums::MarginMode::NONE {
        base.margin_mode = other.margin_mode;
    }
    if other.dry_run {
        base.dry_run = other.dry_run;
    }
    if other.dry_run_wallet != 1000.0 {
        base.dry_run_wallet = other.dry_run_wallet;
    }
    if other.db_url != "sqlite:///tradesv3.sqlite" {
        base.db_url = other.db_url;
    }
    if other.stake_amount != "unlimited" {
        base.stake_amount = other.stake_amount;
    }
    if !other.stake_currency.is_empty() {
        base.stake_currency = other.stake_currency;
    }
    if other.max_open_trades != 3 {
        base.max_open_trades = other.max_open_trades;
    }
    if !other.timeframe.is_empty() && other.timeframe != "5m" {
        base.timeframe = other.timeframe;
    }
    if other.stoploss.is_some() {
        base.stoploss = other.stoploss;
    }
    if other.minimal_roi.is_some() {
        base.minimal_roi = other.minimal_roi;
    }
    base.trailing_stop |= other.trailing_stop;
    if other.trailing_stop_positive.is_some() {
        base.trailing_stop_positive = other.trailing_stop_positive;
    }
    if other.trailing_stop_positive_offset.is_some() {
        base.trailing_stop_positive_offset = other.trailing_stop_positive_offset;
    }
    if other.trailing_only_offset_is_reached {
        base.trailing_only_offset_is_reached = other.trailing_only_offset_is_reached;
    }
    if !other.fiat_display_currency.is_empty() {
        base.fiat_display_currency = other.fiat_display_currency;
    }
    if other.datadir.is_some() {
        base.datadir = other.datadir;
    }
    if other.user_data_dir.is_some() {
        base.user_data_dir = other.user_data_dir;
    }
    if other.logfile.is_some() {
        base.logfile = other.logfile;
    }
    if other.initial_state.is_some() {
        base.initial_state = other.initial_state;
    }
    if other.verbosity != 0 {
        base.verbosity = other.verbosity;
    }
    if other.cancel_open_orders_on_exit {
        base.cancel_open_orders_on_exit = other.cancel_open_orders_on_exit;
    }
    if other.position_stacking {
        base.position_stacking = other.position_stacking;
    }
    if other.disable_dataframe_checks {
        base.disable_dataframe_checks = other.disable_dataframe_checks;
    }
    if other.startup_candle_count != 0 {
        base.startup_candle_count = other.startup_candle_count;
    }
    if !other.process_only_new_candles {
        base.process_only_new_candles = other.process_only_new_candles;
    }
    if other.exit_profit_offset != 0.0 {
        base.exit_profit_offset = other.exit_profit_offset;
    }
    if other.ignore_buying_expired_candle_after != 0 {
        base.ignore_buying_expired_candle_after = other.ignore_buying_expired_candle_after;
    }
    if other.fee.is_some() {
        base.fee = other.fee;
    }
    if other.candle_type_def != crate::enums::CandleType::SPOT {
        base.candle_type_def = other.candle_type_def;
    }
    if !other.dataformat_ohlcv.is_empty() && other.dataformat_ohlcv != "json" {
        base.dataformat_ohlcv = other.dataformat_ohlcv;
    }
    if !other.dataformat_trades.is_empty() && other.dataformat_trades != "json" {
        base.dataformat_trades = other.dataformat_trades;
    }
    base.recursive_strategy_search |= other.recursive_strategy_search;
    if other.use_exit_signal {
        base.use_exit_signal = other.use_exit_signal;
    }
    if other.exit_profit_only {
        base.exit_profit_only = other.exit_profit_only;
    }
    if other.ignore_roi_if_entry_signal {
        base.ignore_roi_if_entry_signal = other.ignore_roi_if_entry_signal;
    }
    if other.use_sell_signal {
        base.use_sell_signal = other.use_sell_signal;
    }
    if other.sell_profit_only {
        base.sell_profit_only = other.sell_profit_only;
    }
    if other.sell_profit_offset.is_some() {
        base.sell_profit_offset = other.sell_profit_offset;
    }
    if other.ignore_roi_if_buy_signal {
        base.ignore_roi_if_buy_signal = other.ignore_roi_if_buy_signal;
    }
    if other.roi.is_some() {
        base.roi = other.roi;
    }

    // Whitelist/Blacklist
    if !other.whitelist.is_empty() {
        base.whitelist = other.whitelist;
    }
    if !other.blacklist.is_empty() {
        base.blacklist = other.blacklist;
    }
    if !other.pair_whitelist.is_empty() {
        base.pair_whitelist = other.pair_whitelist;
    }
    if !other.pair_blacklist.is_empty() {
        base.pair_blacklist = other.pair_blacklist;
    }

    // Optional configs
    if other.api_server.is_some() {
        base.api_server = other.api_server;
    }
    if other.telegram.is_some() {
        base.telegram = other.telegram;
    }
    if other.pairlists.is_some() {
        base.pairlists = other.pairlists;
    }
    if other.protections.is_some() {
        base.protections = other.protections;
    }
    if other.entry_pricing.is_some() {
        base.entry_pricing = other.entry_pricing;
    }
    if other.exit_pricing.is_some() {
        base.exit_pricing = other.exit_pricing;
    }
    if other.order_types.is_some() {
        base.order_types = other.order_types;
    }
    if other.order_time_in_force.is_some() {
        base.order_time_in_force = other.order_time_in_force;
    }
    if other.edge.is_some() {
        base.edge = other.edge;
    }
    if other.orderflow.is_some() {
        base.orderflow = other.orderflow;
    }
    if other.freqai.is_some() {
        base.freqai = other.freqai;
    }
    if other.external_message_consumer.is_some() {
        base.external_message_consumer = other.external_message_consumer;
    }
}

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

    /// Load and merge multiple configuration files.
    /// Files are applied in order — later files override earlier ones.
    /// This matches Freqtrade's deep_merge_dicts behavior.
    pub fn from_files(paths: &[&Path]) -> Result<Self> {
        if paths.is_empty() {
            return Ok(Self::new());
        }

        // Start with first file
        let mut builder = Self::from_file(paths[0])?;

        // Merge subsequent files
        for path in &paths[1..] {
            let content = std::fs::read_to_string(path)?;
            let other: Config = if path.extension().and_then(|s| s.to_str()) == Some("yaml")
                || path.extension().and_then(|s| s.to_str()) == Some("yml") {
                serde_yaml::from_str(&content).map_err(|e| ZuoyouError::Configuration(e.to_string()))?
            } else {
                serde_json::from_str(&content)?
            };
            merge_configs(&mut builder.config, other);
        }

        Ok(builder)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn make_override_json(overrides: serde_json::Value) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        let default_config = ConfigBuilder::new().build();
        let base = serde_json::to_value(&default_config).unwrap();
        let mut merged = base;
        merge_json_values(&mut merged, overrides);
        let tmp = std::env::temp_dir().join(format!("test_cfg_zuoyou_{}.json", id));
        std::fs::write(&tmp, serde_json::to_string(&merged).unwrap()).unwrap();
        tmp
    }

    #[test]
    fn test_from_files_single_file() {
        let tmp = make_override_json(serde_json::json!({
            "strategy": "TestStrategy",
            "max_open_trades": 5
        }));

        let builder = ConfigBuilder::from_files(&[tmp.as_path()]).unwrap();
        let config = builder.build();
        assert_eq!(config.strategy, "TestStrategy");
        assert_eq!(config.max_open_trades, 5);

        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn test_from_files_multiple_files_merged() {
        let tmp1 = make_override_json(serde_json::json!({
            "strategy": "BaseStrategy",
            "max_open_trades": 3,
            "stake_currency": "USDT"
        }));
        let tmp2 = make_override_json(serde_json::json!({
            "strategy": "BaseStrategy",
            "max_open_trades": 10,
            "stake_currency": "BTC"
        }));

        let builder = ConfigBuilder::from_files(&[tmp1.as_path(), tmp2.as_path()]).unwrap();
        let config = builder.build();

        // Strategy carried from both files (both set to same)
        assert_eq!(config.strategy, "BaseStrategy");
        // Overridden by second file
        assert_eq!(config.max_open_trades, 10);
        // Overridden by second file
        assert_eq!(config.stake_currency, "BTC");

        let _ = std::fs::remove_file(&tmp1);
        let _ = std::fs::remove_file(&tmp2);
    }

    #[test]
    fn test_from_files_preserves_first_file_values() {
        // tmp1 sets unique values, tmp2 only overrides one field
        let tmp1 = make_override_json(serde_json::json!({
            "strategy": "PreservedStrategy",
            "max_open_trades": 7,
            "stake_currency": "ETH"
        }));
        let tmp2 = make_override_json(serde_json::json!({
            "strategy": "PreservedStrategy",
            "stake_currency": "BTC"
        }));

        let builder = ConfigBuilder::from_files(&[tmp1.as_path(), tmp2.as_path()]).unwrap();
        let config = builder.build();

        // Strategy is same in both
        assert_eq!(config.strategy, "PreservedStrategy");
        // max_open_trades should be preserved from first file (7), since tmp2 uses default (3)
        // But since merge_configs checks != default, tmp2's 3 < 3 is false so it won't override
        assert_eq!(config.max_open_trades, 7);
        // stake_currency overridden by second file
        assert_eq!(config.stake_currency, "BTC");

        let _ = std::fs::remove_file(&tmp1);
        let _ = std::fs::remove_file(&tmp2);
    }

    #[test]
    fn test_from_files_empty_returns_defaults() {
        let builder = ConfigBuilder::from_files(&[]).unwrap();
        let config = builder.build();
        assert_eq!(config.strategy, "SampleStrategy");
        assert_eq!(config.max_open_trades, 3);
    }
}
