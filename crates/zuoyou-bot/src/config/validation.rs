use crate::config::types::Config;
use crate::constants::UNLIMITED_STAKE_AMOUNT;
use crate::errors::{ZuoyouError, Result};

/// Validate configuration (basic validation)
pub fn validate_config(config: &Config) -> Result<()> {
    // Validate exchange configuration
    if !config.dry_run
        && (config.exchange.key.is_none() || config.exchange.secret.is_none()) {
            return Err(ZuoyouError::Configuration(
                "Exchange API credentials required for live trading".to_string()
            ));
        }

    // Validate stake amount
    if config.stake_amount != "unlimited"
        && config.stake_amount.parse::<f64>().is_err() {
            return Err(ZuoyouError::Configuration(
                format!("Invalid stake_amount: {}", config.stake_amount)
            ));
        }

    // Validate max_open_trades
    if config.max_open_trades == 0 {
        return Err(ZuoyouError::Configuration(
            "max_open_trades must be greater than 0".to_string()
        ));
    }

    // Validate stoploss
    if let Some(stoploss) = config.stoploss {
        if stoploss >= 0.0 {
            return Err(ZuoyouError::Configuration(
                "stoploss must be negative".to_string()
            ));
        }
    }

    // Validate ROI table
    if let Some(ref roi) = config.minimal_roi {
        for (key, value) in roi {
            if key.parse::<i64>().is_err() {
                return Err(ZuoyouError::Configuration(
                    format!("Invalid ROI key: {}", key)
                ));
            }
            if *value < 0.0 {
                return Err(ZuoyouError::Configuration(
                    format!("ROI value must be non-negative: {}", value)
                ));
            }
        }
    }

    // Validate API server configuration
    if let Some(ref api_config) = config.api_server {
        if api_config.listen_port == 0 {
            return Err(ZuoyouError::Configuration(
                "Invalid API server port".to_string()
            ));
        }
    }

    Ok(())
}

/// Validate configuration consistency
/// Should be ran after loading both configuration and strategy,
/// since strategies can set certain configuration settings too.
pub fn validate_config_consistency(config: &Config) -> Result<()> {
    // Validate trailing stoploss
    _validate_trailing_stoploss(config)?;
    
    // Validate price config
    _validate_price_config(config)?;
    
    // Validate whitelist
    _validate_whitelist(config)?;
    
    // Validate unlimited amount
    _validate_unlimited_amount(config)?;
    
    // Validate ask orderbook
    _validate_ask_orderbook(config)?;
    
    // Validate FreqAI config
    _validate_freqai_config(config)?;
    
    // Run basic config validation
    validate_config(config)?;
    
    Ok(())
}

/// Validate trailing stoploss configuration
fn _validate_trailing_stoploss(config: &Config) -> Result<()> {
    // Check stoploss is not 0
    if let Some(stoploss) = config.stoploss {
        if stoploss == 0.0 {
            return Err(ZuoyouError::Configuration(
                "The config stoploss needs to be different from 0 to avoid problems with sell orders.".to_string()
            ));
        }
    }
    
    // Skip if trailing stoploss is not activated
    if !config.trailing_stop {
        return Ok(());
    }
    
    let tsl_positive = config.trailing_stop_positive.unwrap_or(0.0);
    let tsl_offset = config.trailing_stop_positive_offset.unwrap_or(0.0);
    let tsl_only_offset = config.trailing_only_offset_is_reached;
    
    if tsl_only_offset && tsl_positive == 0.0 {
        return Err(ZuoyouError::Configuration(
            "The config trailing_only_offset_is_reached needs trailing_stop_positive to be more than 0 in your config.".to_string()
        ));
    }
    
    if tsl_positive > 0.0 && 0.0 < tsl_offset && tsl_offset <= tsl_positive {
        return Err(ZuoyouError::Configuration(
            "The config trailing_stop_positive_offset needs to be greater than trailing_stop_positive in your config.".to_string()
        ));
    }
    
    // Check if trailing_stop_positive is explicitly set to 0
    if config.trailing_stop_positive == Some(0.0) {
        return Err(ZuoyouError::Configuration(
            "The config trailing_stop_positive needs to be different from 0 to avoid problems with sell orders.".to_string()
        ));
    }
    
    Ok(())
}

/// Validate price configuration
fn _validate_price_config(config: &Config) -> Result<()> {
    // When using market orders, price sides must be using the "other" side of the price
    if let Some(ref order_types) = config.order_types {
        if order_types.entry == "market" {
            if let Some(ref entry_pricing) = config.entry_pricing {
                if !matches!(entry_pricing.price_side.as_str(), "ask" | "other") {
                    return Err(ZuoyouError::Configuration(
                        "Market entry orders require entry_pricing.price_side = 'other'.".to_string()
                    ));
                }
            }
        }
        
        if order_types.exit == "market" {
            if let Some(ref exit_pricing) = config.exit_pricing {
                if !matches!(exit_pricing.price_side.as_str(), "bid" | "other") {
                    return Err(ZuoyouError::Configuration(
                        "Market exit orders require exit_pricing.price_side = 'other'.".to_string()
                    ));
                }
            }
        }
    }
    
    Ok(())
}

/// Validate whitelist configuration
fn _validate_whitelist(config: &Config) -> Result<()> {
    // StaticPairList requires pair_whitelist to be set
    if let Some(ref pairlists) = config.pairlists {
        for pl in pairlists {
            if pl.method == "StaticPairList" && config.exchange.pair_whitelist.is_empty() {
                return Err(ZuoyouError::Configuration(
                    "StaticPairList requires pair_whitelist to be set.".to_string()
                ));
            }
        }
    }
    
    Ok(())
}

/// Validate unlimited amount configuration
fn _validate_unlimited_amount(config: &Config) -> Result<()> {
    // Either max_open_trades or stake_amount need to be set
    let max_open_trades_unlimited = config.max_open_trades == -1 || config.max_open_trades == i32::MAX;
    let stake_amount_unlimited = config.stake_amount == UNLIMITED_STAKE_AMOUNT;
    
    if max_open_trades_unlimited && stake_amount_unlimited {
        return Err(ZuoyouError::Configuration(
            "`max_open_trades` and `stake_amount` cannot both be unlimited.".to_string()
        ));
    }
    
    Ok(())
}

/// Validate ask orderbook configuration
fn _validate_ask_orderbook(config: &Config) -> Result<()> {
    if let Some(ref exit_pricing) = config.exit_pricing {
        let ob_min = exit_pricing.order_book_min;
        let ob_max = exit_pricing.order_book_max;
        
        if exit_pricing.use_order_book && ob_min.is_some() && ob_max.is_some() {
            if ob_min != ob_max {
                return Err(ZuoyouError::Configuration(
                    "Using order_book_max != order_book_min in exit_pricing is no longer supported. Please pick one value and use `order_book_top` in the future.".to_string()
                ));
            }
        }
    }
    
    Ok(())
}

/// Validate FreqAI configuration
fn _validate_freqai_config(config: &Config) -> Result<()> {
    // Check if FreqAI is enabled but no config provided
    if config.freqai.is_none() {
        return Ok(());
    }
    
    let freqai = config.freqai.as_ref().unwrap();
    
    if !freqai.enabled {
        return Ok(());
    }
    
    // Validate FreqAI parameters
    if freqai.identifier.is_empty() {
        return Err(ZuoyouError::Configuration(
            "FreqAI identifier must not be empty.".to_string()
        ));
    }
    
    Ok(())
}
