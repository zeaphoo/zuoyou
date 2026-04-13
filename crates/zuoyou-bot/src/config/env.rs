/// Environment variable support for configuration
/// Allows overriding config values via environment variables
use crate::config::Config;
use std::env;
use tracing::{info, warn, debug};

/// Environment variable loader
pub struct EnvLoader;

impl EnvLoader {
    /// Load configuration from environment variables
    /// Overrides values in the existing config
    pub fn load_from_env(config: &mut Config) {
        debug!("Loading configuration from environment variables");

        // Strategy
        if let Ok(val) = env::var("ZUOYOU_STRATEGY") {
            info!("Overriding strategy from env: {}", val);
            config.strategy = val;
        }

        // Strategy path
        if let Ok(val) = env::var("ZUOYOU_STRATEGY_PATH") {
            info!("Overriding strategy_path from env: {}", val);
            config.strategy_path = Some(val);
        }

        // Exchange configuration
        if let Ok(val) = env::var("ZUOYOU_EXCHANGE_NAME") {
            info!("Overriding exchange name from env: {}", val);
            config.exchange.name = val;
        }

        if let Ok(val) = env::var("ZUOYOU_EXCHANGE_KEY") {
            debug!("Overriding exchange key from env");
            config.exchange.key = Some(val);
        }

        if let Ok(val) = env::var("ZUOYOU_EXCHANGE_SECRET") {
            debug!("Overriding exchange secret from env");
            config.exchange.secret = Some(val);
        }

        // Trading mode
        if let Ok(val) = env::var("ZUOYOU_TRADING_MODE") {
            match val.to_lowercase().as_str() {
                "spot" => config.trading_mode = crate::enums::TradingMode::SPOT,
                "margin" => config.trading_mode = crate::enums::TradingMode::MARGIN,
                "futures" => config.trading_mode = crate::enums::TradingMode::FUTURES,
                _ => warn!("Invalid trading mode in env: {}", val),
            }
            info!("Overriding trading_mode from env: {}", val);
        }

        // Margin mode
        if let Ok(val) = env::var("ZUOYOU_MARGIN_MODE") {
            match val.to_lowercase().as_str() {
                "isolated" => config.margin_mode = crate::enums::MarginMode::ISOLATED,
                "cross" => config.margin_mode = crate::enums::MarginMode::CROSS,
                "none" => config.margin_mode = crate::enums::MarginMode::NONE,
                _ => warn!("Invalid margin mode in env: {}", val),
            }
            info!("Overriding margin_mode from env: {}", val);
        }

        // Dry run
        if let Ok(val) = env::var("ZUOYOU_DRY_RUN") {
            if let Ok(bool_val) = val.parse::<bool>() {
                info!("Overriding dry_run from env: {}", bool_val);
                config.dry_run = bool_val;
            } else {
                warn!("Invalid dry_run value in env: {}", val);
            }
        }

        // Dry run wallet
        if let Ok(val) = env::var("ZUOYOU_DRY_RUN_WALLET") {
            if let Ok(f64_val) = val.parse::<f64>() {
                info!("Overriding dry_run_wallet from env: {}", f64_val);
                config.dry_run_wallet = f64_val;
            } else {
                warn!("Invalid dry_run_wallet value in env: {}", val);
            }
        }

        // Database URL
        if let Ok(val) = env::var("ZUOYOU_DB_URL") {
            info!("Overriding db_url from env");
            config.db_url = val;
        }

        // Stake amount
        if let Ok(val) = env::var("ZUOYOU_STAKE_AMOUNT") {
            info!("Overriding stake_amount from env: {}", val);
            config.stake_amount = val;
        }

        // Max open trades
        if let Ok(val) = env::var("ZUOYOU_MAX_OPEN_TRADES") {
            if let Ok(i32_val) = val.parse::<i32>() {
                info!("Overriding max_open_trades from env: {}", i32_val);
                config.max_open_trades = i32_val;
            } else {
                warn!("Invalid max_open_trades value in env: {}", val);
            }
        }

        // Timeframe
        if let Ok(val) = env::var("ZUOYOU_TIMEFRAME") {
            info!("Overriding timeframe from env: {}", val);
            config.timeframe = val;
        }

        // Stoploss
        if let Ok(val) = env::var("ZUOYOU_STOPLOSS") {
            if let Ok(f64_val) = val.parse::<f64>() {
                info!("Overriding stoploss from env: {}", f64_val);
                config.stoploss = Some(f64_val);
            } else {
                warn!("Invalid stoploss value in env: {}", val);
            }
        }

        // Trailing stop
        if let Ok(val) = env::var("ZUOYOU_TRAILING_STOP") {
            if let Ok(bool_val) = val.parse::<bool>() {
                info!("Overriding trailing_stop from env: {}", bool_val);
                config.trailing_stop = bool_val;
            } else {
                warn!("Invalid trailing_stop value in env: {}", val);
            }
        }

        // Trailing stop positive
        if let Ok(val) = env::var("ZUOYOU_TRAILING_STOP_POSITIVE") {
            if let Ok(f64_val) = val.parse::<f64>() {
                info!("Overriding trailing_stop_positive from env: {}", f64_val);
                config.trailing_stop_positive = Some(f64_val);
            } else {
                warn!("Invalid trailing_stop_positive value in env: {}", val);
            }
        }

        // Trailing stop positive offset
        if let Ok(val) = env::var("ZUOYOU_TRAILING_STOP_POSITIVE_OFFSET") {
            if let Ok(f64_val) = val.parse::<f64>() {
                info!("Overriding trailing_stop_positive_offset from env: {}", f64_val);
                config.trailing_stop_positive_offset = Some(f64_val);
            } else {
                warn!("Invalid trailing_stop_positive_offset value in env: {}", val);
            }
        }

        // Use sell signal
        if let Ok(val) = env::var("ZUOYOU_USE_SELL_SIGNAL") {
            if let Ok(bool_val) = val.parse::<bool>() {
                info!("Overriding use_sell_signal from env: {}", bool_val);
                config.use_sell_signal = bool_val;
            } else {
                warn!("Invalid use_sell_signal value in env: {}", val);
            }
        }

        // Sell profit only
        if let Ok(val) = env::var("ZUOYOU_SELL_PROFIT_ONLY") {
            if let Ok(bool_val) = val.parse::<bool>() {
                info!("Overriding sell_profit_only from env: {}", bool_val);
                config.sell_profit_only = bool_val;
            } else {
                warn!("Invalid sell_profit_only value in env: {}", val);
            }
        }

        // Sell profit offset
        if let Ok(val) = env::var("ZUOYOU_SELL_PROFIT_OFFSET") {
            if let Ok(f64_val) = val.parse::<f64>() {
                info!("Overriding sell_profit_offset from env: {}", f64_val);
                config.sell_profit_offset = Some(f64_val);
            } else {
                warn!("Invalid sell_profit_offset value in env: {}", val);
            }
        }

        // API Server configuration
        if let Ok(val) = env::var("ZUOYOU_API_HOST") {
            info!("API host from env: {}", val);
            if config.api_server.is_none() {
                config.api_server = Some(crate::config::types::ApiServerConfig {
                    listen_ip_address: val.clone(),
                    listen_port: 8080,
                    username: "zuoyou".to_string(),
                    password: "changeme".to_string(),
                    ws_token: None,
                    enabled: true,
                    verbosity: "error".to_string(),
                    enable_openapi: false,
                    jwt_secret_key: "secret".to_string(),
                    cors_origins: vec![],
                });
            } else if let Some(ref mut api) = config.api_server {
                api.listen_ip_address = val;
            }
        }

        // API Server port
        if let Ok(val) = env::var("ZUOYOU_API_PORT") {
            if let Ok(u16_val) = val.parse::<u16>() {
                info!("Overriding API port from env: {}", u16_val);
                if config.api_server.is_none() {
                    config.api_server = Some(crate::config::types::ApiServerConfig {
                        listen_ip_address: "0.0.0.0".to_string(),
                        listen_port: u16_val,
                        username: "zuoyou".to_string(),
                        password: "changeme".to_string(),
                        ws_token: None,
                        enabled: true,
                        verbosity: "error".to_string(),
                        enable_openapi: false,
                        jwt_secret_key: "secret".to_string(),
                        cors_origins: vec![],
                    });
                } else if let Some(ref mut api) = config.api_server {
                    api.listen_port = u16_val;
                }
            } else {
                warn!("Invalid API port value in env: {}", val);
            }
        }

        // API Server enabled - store in a separate env var check
        // Note: ApiServerConfig doesn't have an 'enabled' field
        // The presence of api_server config implies it's enabled

        // Datadir
        if let Ok(val) = env::var("ZUOYOU_DATADIR") {
            info!("Overriding datadir from env: {}", val);
            config.datadir = Some(val);
        }

        // User data directory
        if let Ok(val) = env::var("ZUOYOU_USER_DATA_DIR") {
            info!("Overriding user_data_dir from env: {}", val);
            config.user_data_dir = Some(val);
        }

        debug!("Environment variable loading complete");
    }

    /// Check if a specific environment variable is set
    pub fn has_env(key: &str) -> bool {
        env::var(key).is_ok()
    }

    /// Get environment variable value
    pub fn get_env(key: &str) -> Option<String> {
        env::var(key).ok()
    }

    /// Get environment variable as boolean
    pub fn get_env_bool(key: &str) -> Option<bool> {
        env::var(key).ok().and_then(|v| v.parse::<bool>().ok())
    }

    /// Get environment variable as f64
    pub fn get_env_f64(key: &str) -> Option<f64> {
        env::var(key).ok().and_then(|v| v.parse::<f64>().ok())
    }

    /// Get environment variable as usize
    pub fn get_env_usize(key: &str) -> Option<usize> {
        env::var(key).ok().and_then(|v| v.parse::<usize>().ok())
    }

    /// Get environment variable as u16
    pub fn get_env_u16(key: &str) -> Option<u16> {
        env::var(key).ok().and_then(|v| v.parse::<u16>().ok())
    }

    /// List all ZUOYOU_* environment variables
    pub fn list_zuoyou_env() -> Vec<(String, String)> {
        env::vars()
            .filter(|(k, _)| k.starts_with("ZUOYOU_"))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_env_loader_helpers() {
        // Test with non-existent env vars
        assert!(!EnvLoader::has_env("NON_EXISTENT_VAR"));
        assert_eq!(EnvLoader::get_env("NON_EXISTENT_VAR"), None);
        assert_eq!(EnvLoader::get_env_bool("NON_EXISTENT_VAR"), None);
        assert_eq!(EnvLoader::get_env_f64("NON_EXISTENT_VAR"), None);
        assert_eq!(EnvLoader::get_env_usize("NON_EXISTENT_VAR"), None);
        assert_eq!(EnvLoader::get_env_u16("NON_EXISTENT_VAR"), None);
    }
}
