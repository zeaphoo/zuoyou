/// CLI options validation and helper functions
/// 
/// This module provides validation logic and helper functions for CLI options,
/// compatible with freqtrade's cli_options.py.

use crate::errors::{Result, ZuoyouError};
use std::path::Path;

/// Validate exchange name
pub fn validate_exchange(name: &str) -> Result<()> {
    let supported = crate::constants::SUPPORTED_EXCHANGES;
    if supported.contains(&name) {
        Ok(())
    } else {
        Err(ZuoyouError::Configuration(
            format!("Exchange '{}' is not supported. Supported exchanges: {:?}", name, supported)
        ))
    }
}

/// Validate timeframe format
pub fn validate_timeframe(timeframe: &str) -> Result<()> {
    let valid_timeframes = [
        "1m", "3m", "5m", "15m", "30m",
        "1h", "2h", "4h", "6h", "8h", "12h",
        "1d", "3d", "1w", "1M",
    ];
    
    if valid_timeframes.contains(&timeframe) {
        Ok(())
    } else {
        Err(ZuoyouError::Configuration(
            format!("Invalid timeframe: {}. Valid timeframes: {:?}", timeframe, valid_timeframes)
        ))
    }
}

/// Validate data format
pub fn validate_data_format(format: &str) -> Result<()> {
    let valid_formats = ["json", "feather", "parquet", "hdf5"];
    
    if valid_formats.contains(&format.to_lowercase().as_str()) {
        Ok(())
    } else {
        Err(ZuoyouError::Configuration(
            format!("Invalid data format: {}. Valid formats: {:?}", format, valid_formats)
        ))
    }
}

/// Validate trading mode
pub fn validate_trading_mode(mode: &str) -> Result<()> {
    let valid_modes = ["spot", "margin", "futures", "leverage"];
    
    if valid_modes.contains(&mode.to_lowercase().as_str()) {
        Ok(())
    } else {
        Err(ZuoyouError::Configuration(
            format!("Invalid trading mode: {}. Valid modes: {:?}", mode, valid_modes)
        ))
    }
}

/// Validate stake amount
pub fn validate_stake_amount(amount: &str) -> Result<f64> {
    if amount.eq_ignore_ascii_case("unlimited") {
        Ok(-1.0) // Use -1.0 to represent unlimited
    } else {
        match amount.parse::<f64>() {
            Ok(val) if val > 0.0 => Ok(val),
            Ok(_) => Err(ZuoyouError::Configuration(
                "Stake amount must be positive or 'unlimited'".to_string()
            )),
            Err(_) => Err(ZuoyouError::Configuration(
                format!("Invalid stake amount: {}", amount)
            )),
        }
    }
}

/// Validate config file path
pub fn validate_config_path(path: &Path) -> Result<()> {
    if !path.exists() {
        return Err(ZuoyouError::Configuration(
            format!("Config file not found: {}", path.display())
        ));
    }
    
    let extension = path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    
    if extension != "json" && extension != "yaml" && extension != "yml" {
        return Err(ZuoyouError::Configuration(
            format!("Config file must be .json, .yaml, or .yml: {}", path.display())
        ));
    }
    
    Ok(())
}

/// Validate timerange format
pub fn validate_timerange(timerange: &str) -> Result<()> {
    // Timerange formats:
    // - YYYYMMDD-YYYYMMDD
    // - YYYYMMDD-
    // - -YYYYMMDD
    // - Unix timestamps
    
    if timerange.is_empty() {
        return Err(ZuoyouError::Configuration(
            "Timerange cannot be empty".to_string()
        ));
    }
    
    let parts: Vec<&str> = timerange.split('-').collect();
    
    if parts.len() != 2 {
        return Err(ZuoyouError::Configuration(
            format!("Invalid timerange format: {}. Expected format: YYYYMMDD-YYYYMMDD", timerange)
        ));
    }
    
    // Validate start date if present
    if !parts[0].is_empty() {
        validate_date_or_timestamp(parts[0])?;
    }
    
    // Validate end date if present
    if !parts[1].is_empty() {
        validate_date_or_timestamp(parts[1])?;
    }
    
    Ok(())
}

/// Validate date string (YYYYMMDD) or timestamp
fn validate_date_or_timestamp(value: &str) -> Result<()> {
    // Check if it's a timestamp (all digits)
    if value.chars().all(|c| c.is_ascii_digit()) {
        let len = value.len();
        if len == 8 {
            // YYYYMMDD format
            validate_ymd_date(value)
        } else if len == 10 || len == 13 {
            // Unix timestamp (seconds or milliseconds)
            // These are valid
            Ok(())
        } else {
            Err(ZuoyouError::Configuration(
                format!("Invalid timestamp length: {}. Expected 8 (YYYYMMDD), 10 (Unix seconds), or 13 (Unix ms)", len)
            ))
        }
    } else {
        Err(ZuoyouError::Configuration(
            format!("Invalid date/timestamp format: {}", value)
        ))
    }
}

/// Validate YYYYMMDD date format
fn validate_ymd_date(date: &str) -> Result<()> {
    if date.len() != 8 {
        return Err(ZuoyouError::Configuration(
            format!("Invalid date format: {}. Expected YYYYMMDD", date)
        ));
    }
    
    let year: i32 = date[0..4].parse()
        .map_err(|_| ZuoyouError::Configuration(format!("Invalid year in date: {}", date)))?;
    let month: u32 = date[4..6].parse()
        .map_err(|_| ZuoyouError::Configuration(format!("Invalid month in date: {}", date)))?;
    let day: u32 = date[6..8].parse()
        .map_err(|_| ZuoyouError::Configuration(format!("Invalid day in date: {}", date)))?;
    
    if year < 2000 || year > 2100 {
        return Err(ZuoyouError::Configuration(
            format!("Year out of range: {}. Expected 2000-2100", year)
        ));
    }
    
    if month < 1 || month > 12 {
        return Err(ZuoyouError::Configuration(
            format!("Month out of range: {}. Expected 1-12", month)
        ));
    }
    
    if day < 1 || day > 31 {
        return Err(ZuoyouError::Configuration(
            format!("Day out of range: {}. Expected 1-31", day)
        ));
    }
    
    Ok(())
}

/// Validate fee ratio
pub fn validate_fee(fee: f64) -> Result<()> {
    if fee < 0.0 {
        return Err(ZuoyouError::Configuration(
            "Fee ratio cannot be negative".to_string()
        ));
    }
    
    if fee > 0.1 {
        // Warn about unusually high fee (>10%)
        tracing::warn!("Fee ratio {} is unusually high (>10%)", fee);
    }
    
    Ok(())
}

/// Validate max open trades
pub fn validate_max_open_trades(max_trades: i32) -> Result<()> {
    if max_trades < -1 {
        return Err(ZuoyouError::Configuration(
            "Max open trades must be -1 (unlimited) or >= 0".to_string()
        ));
    }
    
    Ok(())
}

/// Validate pair format
pub fn validate_pair(pair: &str) -> Result<()> {
    if !pair.contains('/') {
        return Err(ZuoyouError::Configuration(
            format!("Invalid pair format: {}. Expected BASE/QUOTE", pair)
        ));
    }
    
    let parts: Vec<&str> = pair.split('/').collect();
    if parts.len() != 2 {
        return Err(ZuoyouError::Configuration(
            format!("Invalid pair format: {}. Expected BASE/QUOTE", pair)
        ));
    }
    
    if parts[0].is_empty() || parts[1].is_empty() {
        return Err(ZuoyouError::Configuration(
            format!("Invalid pair format: {}. Base and quote cannot be empty", pair)
        ));
    }
    
    Ok(())
}

/// Validate hyperopt epochs
pub fn validate_epochs(epochs: i32) -> Result<()> {
    if epochs < 1 {
        return Err(ZuoyouError::Configuration(
            "Epochs must be at least 1".to_string()
        ));
    }
    
    if epochs > 100_000 {
        tracing::warn!("Very high number of epochs: {}. This may take a long time.", epochs);
    }
    
    Ok(())
}

/// Validate hyperopt spaces
pub fn validate_spaces(spaces: &[String]) -> Result<()> {
    let valid_spaces = [
        "buy", "sell", "roi", "stoploss", "trailing", "protection", "all"
    ];
    
    for space in spaces {
        if !valid_spaces.contains(&space.as_str()) {
            return Err(ZuoyouError::Configuration(
                format!("Invalid space: {}. Valid spaces: {:?}", space, valid_spaces)
            ));
        }
    }
    
    Ok(())
}

/// Validate job workers
pub fn validate_job_workers(workers: i32) -> Result<()> {
    if workers < 1 {
        return Err(ZuoyouError::Configuration(
            "Job workers must be at least 1".to_string()
        ));
    }
    
    let cpu_count = num_cpus::get() as i32;
    if workers > cpu_count * 2 {
        tracing::warn!(
            "Job workers ({}) exceeds recommended maximum ({}). This may cause performance issues.",
            workers, cpu_count * 2
        );
    }
    
    Ok(())
}

/// Validate export format
pub fn validate_export_format(format: &str) -> Result<()> {
    let valid_formats = ["trades", "signals", "none"];
    
    if valid_formats.contains(&format.to_lowercase().as_str()) {
        Ok(())
    } else {
        Err(ZuoyouError::Configuration(
            format!("Invalid export format: {}. Valid formats: {:?}", format, valid_formats)
        ))
    }
}

/// Validate breakdown unit
pub fn validate_breakdown_unit(unit: &str) -> Result<()> {
    let valid_units = ["day", "week", "month"];
    
    if valid_units.contains(&unit.to_lowercase().as_str()) {
        Ok(())
    } else {
        Err(ZuoyouError::Configuration(
            format!("Invalid breakdown unit: {}. Valid units: {:?}", unit, valid_units)
        ))
    }
}

/// Validate analysis group
pub fn validate_analysis_group(group: &str) -> Result<()> {
    let valid_groups = ["entry", "exit", "enter_tag", "exit_tag"];
    
    if valid_groups.contains(&group.to_lowercase().as_str()) {
        Ok(())
    } else {
        Err(ZuoyouError::Configuration(
            format!("Invalid analysis group: {}. Valid groups: {:?}", group, valid_groups)
        ))
    }
}

/// Validate minimum trades
pub fn validate_min_trades(min_trades: i32) -> Result<()> {
    if min_trades < 0 {
        return Err(ZuoyouError::Configuration(
            "Minimum trades cannot be negative".to_string()
        ));
    }
    
    Ok(())
}

/// Validate port number
pub fn validate_port(port: u16) -> Result<()> {
    if port < 1024 {
        tracing::warn!("Port {} is in the privileged port range (0-1023). May require root privileges.", port);
    }
    
    Ok(())
}

/// Validate strategy name
pub fn validate_strategy_name(name: &str) -> Result<()> {
    if name.is_empty() {
        return Err(ZuoyouError::Configuration(
            "Strategy name cannot be empty".to_string()
        ));
    }
    
    // Check for valid identifier characters
    if !name.chars().next().unwrap().is_alphabetic() && name.chars().next().unwrap() != '_' {
        return Err(ZuoyouError::Configuration(
            format!("Strategy name must start with a letter or underscore: {}", name)
        ));
    }
    
    if !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return Err(ZuoyouError::Configuration(
            format!("Strategy name can only contain letters, numbers, and underscores: {}", name)
        ));
    }
    
    Ok(())
}

/// Validate currency code
pub fn validate_currency(currency: &str) -> Result<()> {
    if currency.len() < 2 || currency.len() > 10 {
        return Err(ZuoyouError::Configuration(
            format!("Invalid currency code length: {}. Expected 2-10 characters", currency)
        ));
    }
    
    if !currency.chars().all(|c| c.is_alphabetic()) {
        return Err(ZuoyouError::Configuration(
            format!("Currency code must contain only letters: {}", currency)
        ));
    }
    
    Ok(())
}

/// Validate days parameter
pub fn validate_days(days: i32) -> Result<()> {
    if days < 1 {
        return Err(ZuoyouError::Configuration(
            "Days must be at least 1".to_string()
        ));
    }
    
    if days > 3650 {
        // More than 10 years
        tracing::warn!("Very large number of days: {}. This may take a long time to download.", days);
    }
    
    Ok(())
}

/// Validate cache age
pub fn validate_cache_age(age: &str) -> Result<()> {
    if age.eq_ignore_ascii_case("none") {
        return Ok(());
    }
    
    // Try to parse as number of days
    match age.parse::<i32>() {
        Ok(days) if days >= 0 => Ok(()),
        Ok(_) => Err(ZuoyouError::Configuration(
            "Cache age must be non-negative".to_string()
        )),
        Err(_) => Err(ZuoyouError::Configuration(
            format!("Invalid cache age: {}. Expected 'none' or number of days", age)
        )),
    }
}

/// Validate dry run wallet amount
pub fn validate_dry_run_wallet(amount: f64) -> Result<()> {
    if amount <= 0.0 {
        return Err(ZuoyouError::Configuration(
            "Dry run wallet amount must be positive".to_string()
        ));
    }
    
    Ok(())
}

/// Validate early stop value
pub fn validate_early_stop(epochs: i32) -> Result<()> {
    if epochs < 1 {
        return Err(ZuoyouError::Configuration(
            "Early stop must be at least 1 epoch".to_string()
        ));
    }
    
    Ok(())
}

/// Validate random state
pub fn validate_random_state(_state: i32) -> Result<()> {
    // Any integer is valid for random state
    Ok(())
}

/// Validate startup candle count
pub fn validate_startup_candle(count: i32) -> Result<()> {
    if count < 0 {
        return Err(ZuoyouError::Configuration(
            "Startup candle count cannot be negative".to_string()
        ));
    }
    
    Ok(())
}

/// Validate minimum trade amount for lookahead analysis
pub fn validate_minimum_trade_amount(amount: i32) -> Result<()> {
    if amount < 1 {
        return Err(ZuoyouError::Configuration(
            "Minimum trade amount must be at least 1".to_string()
        ));
    }
    
    Ok(())
}

/// Validate targeted trade amount for lookahead analysis
pub fn validate_targeted_trade_amount(amount: i32) -> Result<()> {
    if amount < 1 {
        return Err(ZuoyouError::Configuration(
            "Targeted trade amount must be at least 1".to_string()
        ));
    }
    
    Ok(())
}

/// Validate candle type
pub fn validate_candle_type(candle_type: &str) -> Result<()> {
    let valid_types = ["spot", "futures", "mark", "index", "premium", "funding"];
    
    if valid_types.contains(&candle_type.to_lowercase().as_str()) {
        Ok(())
    } else {
        Err(ZuoyouError::Configuration(
            format!("Invalid candle type: {}. Valid types: {:?}", candle_type, valid_types)
        ))
    }
}

/// Validate hyperopt loss function name
pub fn validate_hyperopt_loss(loss: &str) -> Result<()> {
    let valid_losses = crate::constants::HYPEROPT_LOSS_BUILTIN;
    
    if valid_losses.contains(&loss) {
        Ok(())
    } else {
        Err(ZuoyouError::Configuration(
            format!("Invalid hyperopt loss function: {}. Valid losses: {:?}", loss, valid_losses)
        ))
    }
}

/// Validate position stacking compatibility
pub fn validate_position_stacking(enable: bool, max_open_trades: i32) -> Result<()> {
    if enable && max_open_trades == 1 {
        tracing::warn!("Position stacking is enabled but max_open_trades is 1. Position stacking has no effect.");
    }
    
    Ok(())
}

/// Validate timeframe detail compatibility
pub fn validate_timeframe_detail(detail: &str, main_timeframe: &str) -> Result<()> {
    validate_timeframe(detail)?;
    
    // Detail timeframe should be smaller than main timeframe
    let detail_minutes = timeframe_to_minutes(detail)?;
    let main_minutes = timeframe_to_minutes(main_timeframe)?;
    
    if detail_minutes >= main_minutes {
        return Err(ZuoyouError::Configuration(
            format!(
                "Timeframe detail ({}) must be smaller than main timeframe ({})",
                detail, main_timeframe
            )
        ));
    }
    
    Ok(())
}

/// Convert timeframe to minutes for comparison
fn timeframe_to_minutes(timeframe: &str) -> Result<i32> {
    let value: i32 = timeframe[..timeframe.len()-1]
        .parse()
        .map_err(|_| ZuoyouError::Configuration(format!("Invalid timeframe: {}", timeframe)))?;
    
    let unit = &timeframe[timeframe.len()-1..];
    
    let minutes = match unit {
        "m" => value,
        "h" => value * 60,
        "d" => value * 60 * 24,
        "w" => value * 60 * 24 * 7,
        "M" => value * 60 * 24 * 30, // Approximate
        _ => return Err(ZuoyouError::Configuration(format!("Invalid timeframe unit: {}", unit))),
    };
    
    Ok(minutes)
}

/// Validate pairlist configuration
pub fn validate_pairlist_config(pairlist: &[serde_json::Value]) -> Result<()> {
    if pairlist.is_empty() {
        return Err(ZuoyouError::Configuration(
            "Pairlist configuration cannot be empty".to_string()
        ));
    }
    
    // Check for valid pairlist methods
    let valid_methods = crate::constants::AVAILABLE_PAIRLISTS;
    
    for item in pairlist {
        if let Some(method) = item.get("method").and_then(|m| m.as_str()) {
            if !valid_methods.contains(&method) {
                return Err(ZuoyouError::Configuration(
                    format!("Invalid pairlist method: {}. Valid methods: {:?}", method, valid_methods)
                ));
            }
        } else {
            return Err(ZuoyouError::Configuration(
                "Pairlist item must have a 'method' field".to_string()
            ));
        }
    }
    
    Ok(())
}

/// Validate database URL format
pub fn validate_db_url(url: &str) -> Result<()> {
    let valid_prefixes = ["sqlite://", "postgresql://", "mysql://"];
    
    let has_valid_prefix = valid_prefixes.iter().any(|prefix| url.starts_with(prefix));
    
    if !has_valid_prefix && !url.ends_with(".db") && !url.ends_with(".sqlite") {
        return Err(ZuoyouError::Configuration(
            format!("Invalid database URL: {}. Expected sqlite://, postgresql://, mysql://, or .db/.sqlite file", url)
        ));
    }
    
    Ok(())
}

/// Validate UI version format
pub fn validate_ui_version(version: &str) -> Result<()> {
    // Semantic versioning format: x.y.z or x.y.z-prerelease
    let parts: Vec<&str> = version.split('.').collect();
    
    if parts.len() != 3 {
        return Err(ZuoyouError::Configuration(
            format!("Invalid UI version format: {}. Expected semantic versioning (x.y.z)", version)
        ));
    }
    
    for part in &parts[..2] {
        if part.parse::<u32>().is_err() {
            return Err(ZuoyouError::Configuration(
                format!("Invalid version component in: {}", version)
            ));
        }
    }
    
    // Last part may have prerelease suffix
    let last_part = parts[2];
    if last_part.contains('-') {
        let num_part = last_part.split('-').next().unwrap();
        if num_part.parse::<u32>().is_err() {
            return Err(ZuoyouError::Configuration(
                format!("Invalid version component in: {}", version)
            ));
        }
    } else if last_part.parse::<u32>().is_err() {
        return Err(ZuoyouError::Configuration(
            format!("Invalid version component in: {}", version)
        ));
    }
    
    Ok(())
}

/// Validate trade ID
pub fn validate_trade_id(id: i64) -> Result<()> {
    if id < 1 {
        return Err(ZuoyouError::Configuration(
            "Trade ID must be positive".to_string()
        ));
    }
    
    Ok(())
}

/// Validate export filename
pub fn validate_export_filename(filename: &str) -> Result<()> {
    if filename.is_empty() {
        return Err(ZuoyouError::Configuration(
            "Export filename cannot be empty".to_string()
        ));
    }
    
    // Check for invalid characters
    let invalid_chars = ['<', '>', ':', '"', '|', '?', '*'];
    if filename.chars().any(|c| invalid_chars.contains(&c)) {
        return Err(ZuoyouError::Configuration(
            format!("Export filename contains invalid characters: {}", filename)
        ));
    }
    
    Ok(())
}

/// Validate directory path
pub fn validate_directory_path(path: &Path) -> Result<()> {
    if path.exists() && !path.is_dir() {
        return Err(ZuoyouError::Configuration(
            format!("Path is not a directory: {}", path.display())
        ));
    }
    
    Ok(())
}

/// Validate file path
pub fn validate_file_path(path: &Path) -> Result<()> {
    if path.exists() && !path.is_file() {
        return Err(ZuoyouError::Configuration(
            format!("Path is not a file: {}", path.display())
        ));
    }
    
    Ok(())
}

/// Validate percentage value (0-100)
pub fn validate_percentage(value: f64) -> Result<()> {
    if value < 0.0 || value > 100.0 {
        return Err(ZuoyouError::Configuration(
            format!("Percentage must be between 0 and 100: {}", value)
        ));
    }
    
    Ok(())
}

/// Validate ratio value (0-1)
pub fn validate_ratio(value: f64) -> Result<()> {
    if value < 0.0 || value > 1.0 {
        return Err(ZuoyouError::Configuration(
            format!("Ratio must be between 0 and 1: {}", value)
        ));
    }
    
    Ok(())
}
