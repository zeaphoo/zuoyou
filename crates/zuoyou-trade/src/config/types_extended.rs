/// Phase 6: Configuration Validation and Extensions
/// Comprehensive config validation and helper methods

use crate::config::types::{Config, PricingConfig, OrderTypesConfig, TimeInForceConfig};
use crate::errors::{Result, ZuoyouError};
use crate::enums::{TradingMode, MarginMode, RunMode};
use tracing::{warn, info};

/// Validate configuration consistency
/// Mirrors Freqtrade's validate_config_consistency()
pub fn validate_config_consistency(config: &Config) -> Result<()> {
    info!("Validating configuration consistency...");

    // Validate trading mode compatibility
    validate_trading_mode(config)?;

    // Validate margin mode
    validate_margin_mode(config)?;

    // Validate stake amount
    validate_stake_amount(config)?;

    // Validate max_open_trades
    validate_max_open_trades(config)?;

    // Validate whitelist/blacklist
    validate_pairlists(config)?;

    // Validate order types
    validate_order_types(config)?;

    // Validate pricing configuration
    validate_pricing(config)?;

    // Validate timeframe
    validate_timeframe(config)?;

    // Validate unfilled timeout
    validate_unfilled_timeout(config)?;

    // Validate API server
    validate_api_server(config)?;

    // Validate Telegram
    validate_telegram(config)?;

    // Validate ROI configuration
    validate_roi(config)?;

    // Validate trailing stop
    validate_trailing_stop(config)?;

    // Validate external message consumer
    validate_external_message_consumer(config)?;

    info!("Configuration validation passed");
    Ok(())
}

fn validate_trading_mode(config: &Config) -> Result<()> {
    match config.trading_mode {
        TradingMode::SPOT => {
            if config.margin_mode != MarginMode::NONE {
                return Err(ZuoyouError::Configuration(
                    "Margin mode must be 'none' for spot trading".to_string(),
                ));
            }
        }
        TradingMode::MARGIN => {
            if config.margin_mode == MarginMode::NONE {
                warn!("Trading in margin mode without explicit margin mode setting. Defaulting to isolated.");
            }
        }
        TradingMode::FUTURES => {
            if config.margin_mode == MarginMode::NONE {
                warn!("Trading in futures mode without explicit margin mode setting. Defaulting to isolated.");
            }
        }
    }
    Ok(())
}

fn validate_margin_mode(config: &Config) -> Result<()> {
    match config.margin_mode {
        MarginMode::ISOLATED | MarginMode::NONE => Ok(()),
        MarginMode::CROSS => {
            if config.trading_mode == TradingMode::SPOT {
                return Err(ZuoyouError::Configuration(
                    "Cross margin mode is not available for spot trading".to_string(),
                ));
            }
            warn!("Cross margin mode detected. Liquidation price calculation will consider all positions.");
            Ok(())
        }
    }
}

fn validate_stake_amount(config: &Config) -> Result<()> {
    if config.stake_amount.is_empty() {
        return Err(ZuoyouError::Configuration(
            "stake_amount cannot be empty".to_string(),
        ));
    }

    if config.stake_amount != "unlimited" {
        let amount: f64 = config.stake_amount.parse().map_err(|_| {
            ZuoyouError::Configuration(format!(
                "Invalid stake_amount '{}'. Must be a number or 'unlimited'",
                config.stake_amount
            ))
        })?;

        if amount <= 0.0 {
            return Err(ZuoyouError::Configuration(
                "stake_amount must be positive".to_string(),
            ));
        }
    }

    Ok(())
}

fn validate_max_open_trades(config: &Config) -> Result<()> {
    if config.max_open_trades < -1 {
        return Err(ZuoyouError::Configuration(
            "max_open_trades must be >= -1 (where -1 means unlimited)".to_string(),
        ));
    }
    if config.max_open_trades == 0 {
        warn!("max_open_trades is set to 0 - no trades will be opened");
    }
    Ok(())
}

fn validate_pairlists(config: &Config) -> Result<()> {
    // Check for overlap between whitelist and blacklist
    let whitelist: std::collections::HashSet<_> = config.whitelist.iter().collect();
    let blacklist: std::collections::HashSet<_> = config.pair_blacklist.iter().collect();

    let overlap: Vec<_> = whitelist.intersection(&blacklist).collect();
    if !overlap.is_empty() {
        warn!("Pairs found in both whitelist and blacklist: {:?}", overlap);
    }

    if config.whitelist.is_empty() && config.pairlists.is_none() {
        warn!("No whitelist or pairlists configured. Bot will not trade any pairs.");
    }

    Ok(())
}

fn validate_order_types(config: &Config) -> Result<()> {
    if let Some(ref order_types) = config.order_types {
        // Validate emergency exit order type
        if let Some(ref emergency) = order_types.emergency_exit {
            if emergency == "limit" {
                warn!("Emergency exit using limit order type. Consider using 'market' for guaranteed exit.");
            }
        }

        // Validate stoploss on exchange
        if order_types.stoploss_on_exchange == Some(true) {
            if order_types.stoploss.is_none() {
                warn!("stoploss_on_exchange is enabled but no stoploss order type specified");
            }
        }
    }
    Ok(())
}

fn validate_pricing(config: &Config) -> Result<()> {
    // Validate entry pricing
    if let Some(ref entry) = config.entry_pricing {
        validate_pricing_config(entry, "entry_pricing")?;
    }

    // Validate exit pricing
    if let Some(ref exit) = config.exit_pricing {
        validate_pricing_config(exit, "exit_pricing")?;
    }

    Ok(())
}

fn validate_pricing_config(pricing: &PricingConfig, name: &str) -> Result<()> {
    if pricing.use_order_book {
        if pricing.order_book_top == 0 {
            return Err(ZuoyouError::Configuration(format!(
                "{}: order_book_top must be >= 1 when use_order_book is enabled",
                name
            )));
        }
        if pricing.order_book_top > 20 {
            warn!("{}: order_book_top is {} which is quite deep in the order book", name, pricing.order_book_top);
        }
    }

    // Validate price_side
    match pricing.price_side.as_str() {
        "same" | "other" | "now" | "bid" | "ask" => {}
        _ => {
            return Err(ZuoyouError::Configuration(format!(
                "{}: Invalid price_side '{}'. Must be one of: same, other, now, bid, ask",
                name, pricing.price_side
            )));
        }
    }

    Ok(())
}

fn validate_timeframe(config: &Config) -> Result<()> {
    if config.timeframe.is_empty() {
        return Err(ZuoyouError::Configuration(
            "timeframe cannot be empty".to_string(),
        ));
    }

    // Validate timeframe format
    let chars: Vec<char> = config.timeframe.chars().collect();
    let has_number = chars.iter().any(|c| c.is_ascii_digit());
    let has_unit = chars.iter().any(|c| matches!(c, 'm' | 'h' | 'd' | 'w'));

    if !has_number || !has_unit {
        return Err(ZuoyouError::Configuration(format!(
            "Invalid timeframe '{}'. Format: <number><unit> (e.g., 5m, 1h, 1d)",
            config.timeframe
        )));
    }

    Ok(())
}

fn validate_unfilled_timeout(config: &Config) -> Result<()> {
    let timeout = &config.unfilledtimeout;

    if let Some(entry) = timeout.entry {
        if entry == 0 {
            warn!("Entry unfilled timeout is 0 - entry orders will never timeout");
        }
    }

    if let Some(exit) = timeout.exit {
        if exit == 0 {
            warn!("Exit unfilled timeout is 0 - exit orders will never timeout");
        }
    }

    Ok(())
}

fn validate_api_server(config: &Config) -> Result<()> {
    if let Some(ref api) = config.api_server {
        if api.enabled {
            if api.jwt_secret_key.is_empty() || api.jwt_secret_key == "super-secret" {
                warn!("API server: Using default JWT secret key. This is a security risk!");
            }
            if api.password.is_empty() || api.password == "super-secret" {
                warn!("API server: Using default password. This is a security risk!");
            }
            if api.listen_port < 1024 {
                warn!("API server: Using privileged port {}. Consider using a port > 1024", api.listen_port);
            }
        }
    }
    Ok(())
}

fn validate_telegram(config: &Config) -> Result<()> {
    if let Some(ref telegram) = config.telegram {
        if telegram.enabled {
            if telegram.token.is_empty() {
                return Err(ZuoyouError::Configuration(
                    "Telegram is enabled but no token provided".to_string(),
                ));
            }
            if telegram.chat_id.is_empty() {
                return Err(ZuoyouError::Configuration(
                    "Telegram is enabled but no chat_id provided".to_string(),
                ));
            }
        }
    }
    Ok(())
}

fn validate_roi(config: &Config) -> Result<()> {
    if let Some(ref roi) = config.minimal_roi {
        if roi.is_empty() {
            warn!("Minimal ROI is empty - ROI-based exits will not trigger");
            return Ok(());
        }

        // Validate ROI entries
        let mut entries: Vec<(i64, f64)> = Vec::new();
        for (key, value) in roi {
            let duration: i64 = key.parse().map_err(|_| {
                ZuoyouError::Configuration(format!(
                    "Invalid ROI key '{}'. Must be a number (minutes)",
                    key
                ))
            })?;

            if *value < 0.0 {
                return Err(ZuoyouError::Configuration(format!(
                    "ROI value for {} min is negative ({})",
                    key, value
                )));
            }

            entries.push((duration, *value));
        }

        // Sort by duration
        entries.sort_by_key(|e| e.0);

        // Validate that ROI values decrease with time (higher duration = lower ROI threshold)
        for i in 1..entries.len() {
            if entries[i].1 > entries[i - 1].1 {
                warn!(
                    "ROI value at {} min ({}) is higher than at {} min ({})",
                    entries[i].0, entries[i].1, entries[i - 1].0, entries[i - 1].1
                );
            }
        }
    }
    Ok(())
}

fn validate_trailing_stop(config: &Config) -> Result<()> {
    if config.trailing_stop {
        let offset = config.trailing_stop_positive_offset;
        let trailing = config.trailing_stop_positive;

        if let Some(trailing_pct) = trailing {
            if trailing_pct <= 0.0 {
                return Err(ZuoyouError::Configuration(
                    "trailing_stop_positive must be positive when trailing_stop is enabled".to_string(),
                ));
            }
        }

        if let Some(offset_val) = offset {
            if offset_val < 0.0 {
                return Err(ZuoyouError::Configuration(
                    "trailing_stop_positive_offset must be non-negative".to_string(),
                ));
            }

            if config.trailing_only_offset_is_reached {
                warn!("trailing_only_offset_is_reached is enabled - trailing will only start after offset is reached");
            }
        }
    }
    Ok(())
}

fn validate_external_message_consumer(config: &Config) -> Result<()> {
    if let Some(ref emc) = config.external_message_consumer {
        if emc.enabled && emc.producers.is_empty() {
            warn!("External message consumer is enabled but no producers configured");
        }

        for producer in &emc.producers {
            if producer.ws_token.is_empty() {
                return Err(ZuoyouError::Configuration(format!(
                    "External message consumer producer '{}' has no ws_token",
                    producer.name
                )));
            }
        }
    }
    Ok(())
}

/// Apply default values to configuration
pub fn apply_config_defaults(config: &mut Config) {
    // Apply order type defaults
    if config.order_types.is_none() {
        config.order_types = Some(OrderTypesConfig {
            entry: "limit".to_string(),
            exit: "limit".to_string(),
            emergency_exit: Some("market".to_string()),
            force_exit: Some("market".to_string()),
            force_entry: Some("limit".to_string()),
            stoploss: Some("limit".to_string()),
            stoploss_on_exchange: Some(false),
            stoploss_on_exchange_interval: Some(60),
        });
    }

    // Apply time in force defaults
    if config.order_time_in_force.is_none() {
        config.order_time_in_force = Some(TimeInForceConfig {
            entry: "GTC".to_string(),
            exit: "GTC".to_string(),
        });
    }

    // Apply entry pricing defaults
    if config.entry_pricing.is_none() {
        config.entry_pricing = Some(PricingConfig {
            price_side: "same".to_string(),
            use_order_book: false,
            order_book_top: 1,
            order_book_min: None,
            order_book_max: None,
            price_last_balance: None,
            check_depth_of_market: None,
        });
    }

    // Apply exit pricing defaults
    if config.exit_pricing.is_none() {
        config.exit_pricing = Some(PricingConfig {
            price_side: "same".to_string(),
            use_order_book: false,
            order_book_top: 1,
            order_book_min: None,
            order_book_max: None,
            price_last_balance: None,
            check_depth_of_market: None,
        });
    }

    // Sync pair_whitelist with whitelist
    if config.pair_whitelist.is_empty() && !config.whitelist.is_empty() {
        config.pair_whitelist = config.whitelist.clone();
    }
    if !config.pair_whitelist.is_empty() && config.whitelist.is_empty() {
        config.whitelist = config.pair_whitelist.clone();
    }

    // Sync pair_blacklist with blacklist
    if config.pair_blacklist.is_empty() && !config.blacklist.is_empty() {
        config.pair_blacklist = config.blacklist.clone();
    }
}

/// Check if the configuration is for dry run mode
pub fn is_dry_run(config: &Config) -> bool {
    config.dry_run || config.runmode == RunMode::DRY_RUN
}

/// Get the effective stake amount for a trade
pub fn get_effective_stake(config: &Config, available_balance: f64) -> f64 {
    if config.stake_amount == "unlimited" {
        // Divide available balance by max open trades
        if config.max_open_trades > 0 {
            available_balance / config.max_open_trades as f64
        } else {
            available_balance // Unlimited trades = use all balance
        }
    } else {
        config.stake_amount.parse().unwrap_or(100.0)
    }
}

/// Get entry order type from config
pub fn get_entry_order_type(config: &Config) -> &str {
    config
        .order_types
        .as_ref()
        .map(|o| o.entry.as_str())
        .unwrap_or("limit")
}

/// Get exit order type from config
pub fn get_exit_order_type(config: &Config) -> &str {
    config
        .order_types
        .as_ref()
        .map(|o| o.exit.as_str())
        .unwrap_or("limit")
}

/// Get emergency exit order type from config
pub fn get_emergency_exit_order_type(config: &Config) -> &str {
    config
        .order_types
        .as_ref()
        .and_then(|o| o.emergency_exit.as_deref())
        .unwrap_or("market")
}

/// Get time in force for entry from config
pub fn get_entry_time_in_force(config: &Config) -> &str {
    config
        .order_time_in_force
        .as_ref()
        .map(|t| t.entry.as_str())
        .unwrap_or("GTC")
}

/// Get time in force for exit from config
pub fn get_exit_time_in_force(config: &Config) -> &str {
    config
        .order_time_in_force
        .as_ref()
        .map(|t| t.exit.as_str())
        .unwrap_or("GTC")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_timeframe_valid() {
        let config = crate::config::ConfigBuilder::new().build();
        assert!(validate_timeframe(&config).is_ok());
    }

    #[test]
    fn test_get_effective_stake_unlimited() {
        let mut config = crate::config::ConfigBuilder::new().build();
        config.stake_amount = "unlimited".to_string();
        config.max_open_trades = 3;

        let stake = get_effective_stake(&config, 3000.0);
        assert!((stake - 1000.0).abs() < 0.01);
    }

    #[test]
    fn test_get_effective_stake_fixed() {
        let mut config = crate::config::ConfigBuilder::new().build();
        config.stake_amount = "500".to_string();

        let stake = get_effective_stake(&config, 10000.0);
        assert!((stake - 500.0).abs() < 0.01);
    }

    #[test]
    fn test_apply_config_defaults() {
        let mut config = crate::config::ConfigBuilder::new().build();
        apply_config_defaults(&mut config);

        assert!(config.order_types.is_some());
        assert!(config.order_time_in_force.is_some());
        assert!(config.entry_pricing.is_some());
        assert!(config.exit_pricing.is_some());
    }
}
