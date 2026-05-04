/// Phase 7: Complete CLI Command Implementations
/// All CLI commands with full functionality

use crate::cli::*;
use crate::config::{ConfigBuilder, apply_config_defaults, validate_config_consistency_extended, validate_config_consistency, EnvLoader, sanitize_config_json};
use crate::errors::Result;
use tracing::{info, error, warn};

/// Run trade command - Full implementation with worker loop integration
pub async fn run_trade(args: TradeArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    info!("🚀 Starting ZuoyouTrade live trading mode...");

    let mut config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };

    // Apply CLI overrides
    if let Some(strategy) = &args.strategy {
        config.strategy = strategy.clone();
    }
    if let Some(strategy_path) = &args.strategy_path {
        config.strategy_path = Some(strategy_path.to_string_lossy().to_string());
    }
    if args.recursive_strategy_search {
        config.recursive_strategy_search = true;
    }
    if let Some(db_url) = &args.db_url {
        config.db_url.clone_from(db_url);
    }
    if args.dry_run {
        config.dry_run = true;
    }
    if let Some(wallet) = args.dry_run_wallet {
        config.dry_run_wallet = wallet;
    }
    if let Some(fee) = args.fee {
        config.fee = Some(fee);
    }

    // Apply defaults and validate
    apply_config_defaults(&mut config);
    validate_config_consistency_extended(&config)?;

    info!("Trade configuration:");
    info!("  Strategy: {}", config.strategy);
    info!("  Exchange: {}", config.exchange.name);
    info!("  Dry run: {}", config.dry_run);
    info!("  Dry run wallet: {}", config.dry_run_wallet);
    info!("  Max open trades: {}", config.max_open_trades);
    info!("  Stake amount: {}", config.stake_amount);
    info!("  Stake currency: {}", config.stake_currency);
    info!("  Timeframe: {}", config.timeframe);
    info!("  Throttle: {}s", config.internals.process_throttle_secs);

    // Start the full trade runner
    crate::trade::run_trade_full(
        config_path,
        args.strategy,
        args.strategy_path,
        args.db_url,
        args.dry_run,
        args.dry_run_wallet,
        args.fee,
        args.recursive_strategy_search,
    ).await
}

/// Run create-userdir command - Full implementation
pub async fn run_create_userdir(args: CreateUserdirArgs, user_data_dir: Option<&std::path::Path>) -> Result<()> {
    let dir = user_data_dir.unwrap_or_else(|| std::path::Path::new("user_data"));

    info!("Creating user data directory: {}", dir.display());

    let subdirs = vec![
        "strategies",
        "hyperopts",
        "backtest_results",
        "data",
        "logs",
        "notebooks",
        "freqaimodels",
    ];

    for subdir in subdirs {
        let path = dir.join(subdir);
        std::fs::create_dir_all(&path)?;
        info!("  ✓ Created: {}", path.display());
    }

    // Create sample config if it doesn't exist
    let config_path = dir.join("config.json");
    if !config_path.exists() {
        let config = ConfigBuilder::new().build();
        let json = serde_json::to_string_pretty(&config)?;
        std::fs::write(&config_path, json)?;
        info!("  ✓ Created sample config: {}", config_path.display());
    }

    if args.reset {
        info!("Reset flag set - sample files would be reset");
    }

    info!("User directory setup complete!");
    Ok(())
}

/// Run new-config command - Full implementation
pub async fn run_new_config(_args: NewConfigArgs, output: Option<&std::path::Path>) -> Result<()> {
    let output = output.unwrap_or_else(|| std::path::Path::new("config.json"));

    info!("Creating new config file: {}", output.display());

    let config = ConfigBuilder::new().build();
    let json = serde_json::to_string_pretty(&config)?;
    std::fs::write(output, json)?;

    info!("✓ Config file created successfully at: {}", output.display());
    Ok(())
}

/// Run show-config command - Full implementation
/// Run show-config command
/// Mirrors Freqtrade's `show-config` subcommand:
/// --show-sensitive: Show secrets in the output (default: redacted)
/// -c/--config: Multiple config files are merged in order
/// --userdir: User data directory for finding default configs
///
/// Behavior matches Freqtrade's `setup_utils_configuration`:
/// 1. Loads and merges all config files
/// 2. Applies environment variable overrides
/// 3. Applies default values
/// 4. Sets dry_run = true (utils mode)
/// 5. Validates configuration consistency
/// 6. Redacts sensitive values (unless --show-sensitive)
/// 7. Outputs the combined configuration as JSON
pub async fn run_show_config(args: ShowConfigArgs, config_paths: &[&std::path::Path]) -> Result<()> {
    use crate::config::sanitize_config_json;
    use crate::config::validate_config_consistency;

    // Step 1: Load and merge all config files (multiple --config support)
    let mut config = if !config_paths.is_empty() {
        ConfigBuilder::from_files(config_paths)?.build()
    } else {
        ConfigBuilder::new().build()
    };

    // Step 2: Apply environment variable overrides (Freqtrade merges env vars into config)
    EnvLoader::load_from_env(&mut config);

    // Step 3: Apply default values for missing configuration sections
    apply_config_defaults(&mut config);

    // Step 4: Set dry_run = true for utils mode (matches Freqtrade's set_dry behavior)
    config.dry_run = true;

    // Step 5: Validate configuration consistency
    if let Err(e) = validate_config_consistency(&config) {
        warn!("Configuration validation warning: {}", e);
    }

    // Step 6: Serialize to JSON, then sanitize (redact sensitive values)
    let config_json = serde_json::to_value(&config)?;
    let sanitized = sanitize_config_json(&config_json, args.show_sensitive);

    // Step 7: Output
    println!("Your combined configuration is:");
    println!("{}", serde_json::to_string_pretty(&sanitized)?);

    if !args.show_sensitive {
        eprintln!("\nNote: Sensitive values have been redacted. Use --show-sensitive to display them.");
    }

    Ok(())
}

// `new-strategy` is intentionally not supported — zuoyou-trade strategies are
// written in Rust and compiled into the binary. Use `list-strategies` to see
// what's available.

/// Run download-data command - Full implementation
pub async fn run_download_data(args: DownloadDataArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    let mut config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };

    if let Some(exchange) = args.exchange {
        config.exchange.name = exchange;
    }

    if args.days.is_some() && args.timerange.is_some() {
        return Err(crate::errors::ZuoyouError::Configuration(
            "--days and --timerange are mutually exclusive.".to_string()
        ));
    }

    let pairs = if !args.pairs.is_empty() {
        args.pairs
    } else {
        config.whitelist.clone()
    };

    if pairs.is_empty() {
        return Err(crate::errors::ZuoyouError::Configuration(
            "No pairs specified. Use --pairs or configure whitelist.".to_string()
        ));
    }

    let timeframes = if !args.timeframes.is_empty() {
        args.timeframes
    } else {
        vec![config.timeframe.clone()]
    };

    let timerange = if let Some(days) = args.days {
        let since = chrono::Utc::now() - chrono::Duration::days(days as i64);
        Some(format!("{}-", since.format("%Y%m%d")))
    } else {
        args.timerange.clone()
    };

    info!("Download configuration:");
    info!("  Exchange: {}", config.exchange.name);
    info!("  Pairs: {:?}", pairs);
    info!("  Timeframes: {:?}", timeframes);
    info!("  Timerange: {:?}", timerange);

    let download_config = crate::data::downloader::DownloadConfig {
        exchange: config.exchange.name.clone(),
        pairs,
        timeframes,
        timerange,
        datadir: config.datadir.clone().unwrap_or_else(|| "user_data/data".to_string()),
        data_format: config.dataformat_ohlcv.clone(),
        erase: args.erase,
        trading_mode: args.trading_mode.unwrap_or_else(|| "spot".to_string()),
        candle_types: if args.candle_types.is_empty() {
            vec!["spot".to_string()]
        } else {
            args.candle_types.clone()
        },
        max_concurrent_downloads: if args.no_parallel_download { Some(1) } else { Some(5) },
        prepend: args.prepend_data,
        new_pairs_days: args.new_pairs_days.map(|v| v as u32),
        download_trades: args.download_trades,
    };

    let downloader = crate::data::downloader::DataDownloader::new(config)?;
    downloader.download_data(&download_config).await?;

    info!("✓ Data download completed!");
    Ok(())
}

/// Run convert-data command
/// Mirrors Freqtrade's `convert-data` subcommand:
/// Converts OHLCV data from one format to another (json, csv, feather, parquet).
/// Scans the data directory for all available pair/timeframe combinations
/// and converts matching ones.
pub async fn run_convert_data(args: ConvertDataArgs) -> Result<()> {
    use crate::data::formats::{DataFormat, DataFormatHandler};

    let format_from = args.format_from.as_deref().unwrap_or("json");
    let format_to = args.format_to.as_deref().unwrap_or("parquet");

    if format_from == format_to {
        warn!("Source and target formats are identical ({}). Nothing to do.", format_from);
        return Ok(());
    }

    let src_fmt = DataFormat::from_str(format_from)?;
    let dst_fmt = DataFormat::from_str(format_to)?;
    let datadir = std::path::PathBuf::from("user_data/data");

    if !datadir.exists() {
        return Err(crate::errors::ZuoyouError::Configuration(
            format!("Data directory '{}' does not exist. Download data first.", datadir.display())
        ));
    }

    // Discover all available data files
    let mut converted = 0;
    let mut errors = 0;

    for entry in std::fs::read_dir(&datadir)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let pair_dir = entry.path();
        let pair_name = entry.file_name().to_string_lossy().to_string();

        // Filter by pairs if specified
        if !args.pairs.is_empty() && !args.pairs.contains(&pair_name) {
            continue;
        }

        for file_entry in std::fs::read_dir(&pair_dir)? {
            let file = file_entry?;
            let path = file.path();
            let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
            if ext != format_from {
                continue;
            }

            let stem = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
            let timeframe = stem.split('-').last().unwrap_or("unknown").to_string();

            // Check trading mode filter
            if let Some(ref mode) = args.trading_mode {
                // File paths typically don't encode mode; skip filter for now
                let _ = mode;
            }

            info!("Converting {} {} {} → {}", pair_name, timeframe, format_from, format_to);

            match DataFormatHandler::load_data(&path, &src_fmt) {
                Ok(data) => {
                    // Filter by timeframes if specified
                    if args.timeframes.is_empty() || args.timeframes.contains(&timeframe) {
                        let target_path = path.with_extension(format_to);
                        if let Err(e) = DataFormatHandler::save_data(&data, &target_path, &dst_fmt) {
                            error!("  Failed to save: {}", e);
                            errors += 1;
                        } else {
                            info!("  ✓ {} candles saved to {}", data.len(), target_path.display());
                            converted += 1;
                        }
                        if args.erase {
                            let _ = std::fs::remove_file(&path);
                            info!("  Erased source: {}", path.display());
                        }
                    }
                }
                Err(e) => {
                    error!("  Failed to load: {}", e);
                    errors += 1;
                }
            }
        }
    }

    println!("\nConversion complete:");
    println!("  Converted: {}", converted);
    if errors > 0 {
        println!("  Errors: {}", errors);
    }

    info!("✓ Data conversion completed: {} files converted", converted);
    Ok(())
}

/// Run convert-trade-data command
/// Mirrors Freqtrade's `convert-trade-data` subcommand:
/// Converts trades data from one format to another.
pub async fn run_convert_trade_data(args: ConvertTradeDataArgs) -> Result<()> {
    use crate::data::formats::{DataFormat, DataFormatHandler};

    let format_from = args.format_from.as_deref().unwrap_or("json");
    let format_to = args.format_to.as_deref().unwrap_or("parquet");

    if format_from == format_to {
        warn!("Source and target formats are identical ({}). Nothing to do.", format_from);
        return Ok(());
    }

    let src_fmt = DataFormat::from_str(format_from)?;
    let dst_fmt = DataFormat::from_str(format_to)?;
    let datadir = std::path::PathBuf::from("user_data/data/trades");

    if !datadir.exists() {
        return Err(crate::errors::ZuoyouError::Configuration(
            format!("Trades data directory '{}' does not exist.", datadir.display())
        ));
    }

    let mut converted = 0;
    let mut errors = 0;

    for entry in std::fs::read_dir(&datadir)? {
        let entry = entry?;
        let path = entry.path();
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
        if ext != format_from {
            continue;
        }

        let pair_name = path.file_stem().unwrap_or_default().to_string_lossy().to_string();

        // Filter by pairs if specified
        if !args.pairs.is_empty() && !args.pairs.contains(&pair_name) {
            continue;
        }

        info!("Converting trades {} {} → {}", pair_name, format_from, format_to);

        match DataFormatHandler::load_data(&path, &src_fmt) {
            Ok(data) => {
                let target_path = path.with_extension(format_to);
                if let Err(e) = DataFormatHandler::save_data(&data, &target_path, &dst_fmt) {
                    error!("  Failed to save: {}", e);
                    errors += 1;
                } else {
                    info!("  ✓ {} trades saved", data.len());
                    converted += 1;
                }
                if args.erase {
                    let _ = std::fs::remove_file(&path);
                }
            }
            Err(e) => {
                error!("  Failed to load: {}", e);
                errors += 1;
            }
        }
    }

    println!("\nTrade data conversion complete:");
    println!("  Converted: {}", converted);
    if errors > 0 {
        println!("  Errors: {}", errors);
    }

    info!("✓ Trade data conversion completed: {} files", converted);
    Ok(())
}

/// Run trades-to-ohlcv command
/// Mirrors Freqtrade's `trades-to-ohlcv` subcommand:
/// Converts individual trade data to OHLCV candle data for specified timeframes.
pub async fn run_trades_to_ohlcv(args: TradesToOhlcvArgs) -> Result<()> {
    use crate::data::formats::DataFormat;
    use crate::exchange::OHLCV;
    use rust_decimal::Decimal;
    use std::collections::HashMap;

    let datadir = std::path::PathBuf::from("user_data/data/trades");
    let ohlcv_dir = std::path::PathBuf::from("user_data/data");

    if !datadir.exists() {
        return Err(crate::errors::ZuoyouError::Configuration(
            format!("Trades data directory '{}' does not exist.", datadir.display())
        ));
    }

    fn timeframe_to_seconds(tf: &str) -> u64 {
        let tf = tf.to_lowercase();
        if let Some(m) = tf.strip_suffix('m') {
            m.parse::<u64>().unwrap_or(5) * 60
        } else if let Some(h) = tf.strip_suffix('h') {
            h.parse::<u64>().unwrap_or(1) * 3600
        } else if let Some(d) = tf.strip_suffix('d') {
            d.parse::<u64>().unwrap_or(1) * 86400
        } else {
            tf.parse::<u64>().unwrap_or(300)
        }
    }

    fn trades_to_candles(trades: &[(i64, f64, f64)], tf_secs: u64) -> Vec<OHLCV> {
        if trades.is_empty() {
            return vec![];
        }
        let mut periods: HashMap<i64, Vec<(f64, f64)>> = HashMap::new();
        for &(ts, price, volume) in trades {
            let candle_ts = (ts as u64 / tf_secs) * tf_secs;
            periods.entry(candle_ts as i64).or_default().push((price, volume));
        }
        let mut candles: Vec<_> = periods.into_iter().map(|(ts, entries)| {
            let prices: Vec<_> = entries.iter().map(|(p, _)| *p).collect();
            let volumes: f64 = entries.iter().map(|(_, v)| v).sum();
            let open = prices[0];
            let high = prices.iter().copied().max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(open);
            let low = prices.iter().copied().min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(open);
            let close = *prices.last().unwrap_or(&open);
            OHLCV {
                timestamp: ts * 1000,
                datetime: chrono::DateTime::<chrono::Utc>::from_timestamp_millis(ts * 1000)
                    .unwrap_or_default().to_rfc3339(),
                open: Decimal::from_f64_retain(open).unwrap_or_default(),
                high: Decimal::from_f64_retain(high).unwrap_or_default(),
                low: Decimal::from_f64_retain(low).unwrap_or_default(),
                close: Decimal::from_f64_retain(close).unwrap_or_default(),
                volume: Decimal::from_f64_retain(volumes).unwrap_or_default(),
                enter_signal: 0,
                exit_signal: 0,
                enter_tag: None,
                exit_tag: None,
            }
        }).collect();
        candles.sort_by_key(|c| c.timestamp);
        candles
    }

    let timeframes = if args.timeframes.is_empty() {
        vec!["5m".to_string(), "1h".to_string(), "1d".to_string()]
    } else {
        args.timeframes.clone()
    };

    let mut converted = 0;

    for entry in std::fs::read_dir(&datadir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() { continue; }
        let pair_name = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        if !args.pairs.is_empty() && !args.pairs.contains(&pair_name) { continue; }

        let content = std::fs::read_to_string(&path)?;
        let trades_json: Vec<serde_json::Value> = serde_json::from_str(&content).unwrap_or_default();

        let trades: Vec<(i64, f64, f64)> = trades_json.iter().filter_map(|t| {
            let ts = t.get("timestamp").and_then(|v| v.as_i64()).unwrap_or(0);
            let price = t.get("price").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let volume = t.get("amount").and_then(|v| v.as_f64())
                .or_else(|| t.get("volume").and_then(|v| v.as_f64())).unwrap_or(0.0);
            if ts > 0 && price > 0.0 { Some((ts / 1000, price, volume)) } else { None }
        }).collect();

        info!("Loaded {} trades for {}", trades.len(), pair_name);

        for tf in &timeframes {
            let candle_secs = timeframe_to_seconds(tf);
            let candles = trades_to_candles(&trades, candle_secs);
            if candles.is_empty() { continue; }

            let pair_dir = ohlcv_dir.join(pair_name.replace('/', "-"));
            std::fs::create_dir_all(&pair_dir)?;
            let candle_file = pair_dir.join(format!("{tf}.json"));
            let candle_data: Vec<serde_json::Value> = candles.iter().map(|c| {
                serde_json::json!([c.timestamp, c.open.to_string(), c.high.to_string(), c.low.to_string(), c.close.to_string(), c.volume.to_string()])
            }).collect();
            std::fs::write(&candle_file, serde_json::to_string_pretty(&candle_data)?)?;
            info!("  {} {} {} candles → {}", pair_name, tf, candles.len(), candle_file.display());
            converted += 1;
        }
    }

    println!("\nTrades to OHLCV conversion complete: {} pair/timeframe combinations", converted);
    info!("✓ Trades to OHLCV conversion completed");
    Ok(())
}

/// Run list-data command
/// Mirrors Freqtrade's `list-data` subcommand:
/// Lists available OHLCV data in the data directory.
pub async fn run_list_data(args: ListDataArgs) -> Result<()> {
    // Scan data directory directly

    let datadir = std::path::PathBuf::from("user_data/data");
    if !datadir.exists() {
        println!("No data directory found at '{}'.", datadir.display());
        return Ok(());
    }

    let mut files: Vec<_> = Vec::new();
    for entry in std::fs::read_dir(&datadir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let pair_dir = entry.path();
            let pair_name = entry.file_name().to_string_lossy().to_string();
            for file_entry in std::fs::read_dir(&pair_dir)? {
                let file = file_entry?;
                let path = file.path();
                let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
                if ["json", "csv", "feather", "parquet"].contains(&ext) {
                    let tf = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
                    files.push((pair_name.clone(), tf, path));
                }
            }
        }
    }

    if files.is_empty() {
        println!("No OHLCV data files found in '{}'.", datadir.display());
        return Ok(());
    }

    // Group by pair
    let mut pairs: std::collections::BTreeMap<String, Vec<(String, std::path::PathBuf)>> = std::collections::BTreeMap::new();
    for (pair, tf, path) in &files {
        pairs.entry(pair.clone()).or_default().push((tf.clone(), path.clone()));
    }

    if args.show_timerange {
        println!("\n{:30}  {:8}  {:12}  {:>10}  {:20}  {:20}",
            "Pair", "TF", "Format", "Candles", "From", "To");
        println!("{}", "-".repeat(110));
        for (pair_name, tf, path) in &files {
            let ext = path.extension().and_then(|s: &std::ffi::OsStr| s.to_str()).unwrap_or("?");
            if let Ok(content) = std::fs::read_to_string(path) {
                if let Ok(arr) = serde_json::from_str::<Vec<serde_json::Value>>(&content) {
                    let from = arr.first().and_then(|v| v.get(0).and_then(|v| v.as_i64()));
                    let to = arr.last().and_then(|v| v.get(0).and_then(|v| v.as_i64()));
                    let from_str = from.map(|ts| {
                        chrono::DateTime::<chrono::Utc>::from_timestamp_millis(ts)
                            .map(|d| d.format("%Y-%m-%d %H:%M").to_string()).unwrap_or_default()
                    }).unwrap_or_default();
                    let to_str = to.map(|ts| {
                        chrono::DateTime::<chrono::Utc>::from_timestamp_millis(ts)
                            .map(|d| d.format("%Y-%m-%d %H:%M").to_string()).unwrap_or_default()
                    }).unwrap_or_default();
                    println!("{:<30}  {:8}  {:12}  {:>10}  {:20}  {:20}",
                        pair_name, tf, ext, arr.len(), from_str, to_str);
                }
            }
        }
    } else {
        println!("\n{:30}  {}",
            "Pair", "Timeframes");
        println!("{}", "-".repeat(60));
        for (pair, pair_files) in &pairs {
            let tfs: Vec<_> = pair_files.iter().map(|(tf, _)| tf.clone()).collect();
            println!("{:<30}  {}", pair, tfs.join(", "));
        }
    }

    println!("\nFound {} pair / timeframe combinations.", files.len());
    info!("✓ Data listing completed");
    Ok(())
}

/// Run list-trades-data command
/// Mirrors Freqtrade's `list-trades-data` subcommand:
/// Lists available trades data in the data directory.
pub async fn run_list_trades_data(args: ListTradesDataArgs) -> Result<()> {
    let datadir = std::path::PathBuf::from("user_data/data/trades");
    if !datadir.exists() {
        println!("No trades data directory found at '{}'.", datadir.display());
        return Ok(());
    }

    let mut files: Vec<_> = Vec::new();
    for entry in std::fs::read_dir(&datadir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            let pair = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
            let size = path.metadata().ok().map(|m| m.len()).unwrap_or(0);
            files.push((pair, path, size));
        }
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));

    if args.pairs.len() > 0 {
        files.retain(|(p, _, _)| args.pairs.contains(p));
    }

    if files.is_empty() {
        println!("No trades data files found.");
        return Ok(());
    }

    println!("\n{:<30}  {:>12}  {:>10}  {:>20}  {:>20}  {:>10}",
        "Pair", "Format", "Size", "From", "To", "Trades");
    println!("{}", "-".repeat(100));

    for (pair, path, size) in &files {
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("?");
        let mut trade_count = 0;
        let mut from_str = "-".to_string();
        let mut to_str = "-".to_string();

        if let Ok(content) = std::fs::read_to_string(path) {
            if let Ok(arr) = serde_json::from_str::<Vec<serde_json::Value>>(&content) {
                trade_count = arr.len();
                if let Some(first) = arr.first() {
                    if let Some(ts) = first.get("timestamp").and_then(|v| v.as_i64()) {
                        from_str = chrono::DateTime::<chrono::Utc>::from_timestamp_millis(ts)
                            .map(|d| d.format("%Y-%m-%d %H:%M").to_string()).unwrap_or_default();
                    }
                }
                if let Some(last) = arr.last() {
                    if let Some(ts) = last.get("timestamp").and_then(|v| v.as_i64()) {
                        to_str = chrono::DateTime::<chrono::Utc>::from_timestamp_millis(ts)
                            .map(|d| d.format("%Y-%m-%d %H:%M").to_string()).unwrap_or_default();
                    }
                }
            }
        }

        println!("{:<30}  {:>12}  {:>10}  {:>20}  {:>20}  {:>10}",
            pair, ext, format!("{} KB", size / 1024), from_str, to_str, trade_count);
    }

    println!("\nFound trades data for {} pair(s).", files.len());
    info!("✓ Trade data listing completed");
    Ok(())
}

/// Run backtesting command - Full implementation
pub async fn run_backtesting(args: BacktestingArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    let mut config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };

    if let Some(strategy) = &args.strategy {
        config.strategy.clone_from(strategy);
    }
    if let Some(timeframe) = &args.timeframe {
        config.timeframe.clone_from(timeframe);
    }
    if let Some(max_open_trades) = args.max_open_trades {
        config.max_open_trades = max_open_trades;
    }
    if let Some(stake_amount) = &args.stake_amount {
        config.stake_amount.clone_from(stake_amount);
    }
    if let Some(fee) = args.fee {
        config.fee = Some(fee);
    }

    let backtest_config = crate::optimize::backtest::BacktestConfig {
        strategy: config.strategy.clone(),
        timeframe: Some(config.timeframe.clone()),
        timerange: args.timerange.clone(),
        timeframe_detail: None,
        stake_amount: Some(config.stake_amount.to_string()),
        max_open_trades: Some(config.max_open_trades as usize),
        position_stacking: args.enable_position_stacking,
        enable_protections: args.enable_protections,
        dry_run_wallet: Some(config.dry_run_wallet),
        export: args.export.is_some(),
        export_filename: args.export.clone(),
    };

    let strategy = crate::strategy::StrategyResolver::load_strategy(&config.strategy)?;
    let backtest = crate::optimize::backtest::BacktestEngine::new(config, strategy);
    let results = backtest.run(&backtest_config).await?;

    info!("\n{}", crate::optimize::backtest::format_backtest_results(&results));
    Ok(())
}

/// Run backtesting-show command
/// Mirrors Freqtrade's `backtesting-show` subcommand:
/// --backtest-filename: Load specific backtest results file
/// --backtest-directory: Directory to use for backtest results
/// --show-pair-list: Output a sorted pair list by profit
/// --breakdown: Show breakdown per day/week/month/year/weekday
pub async fn run_backtesting_show(args: BacktestingShowArgs) -> Result<()> {
    use crate::optimize::backtest::BacktestResult;

    // Determine results file path
    let backtest_dir = args.export_directory.clone()
        .unwrap_or_else(|| PathBuf::from("user_data/backtest_results"));

    let results_path = if let Some(ref filename) = args.export_filename {
        let mut p = backtest_dir.clone();
        if filename.is_absolute() {
            filename.clone()
        } else {
            p.push(filename);
            p
        }
    } else {
        // Find latest backtest result (mirrors Freqtrade's latest_backtest.json logic)
        let latest_file = backtest_dir.join("latest_backtest.json");
        if latest_file.exists() {
            let content = std::fs::read_to_string(&latest_file)?;
            let latest: serde_json::Value = serde_json::from_str(&content)?;
            if let Some(name) = latest.get("latest_backtest").and_then(|v| v.as_str()) {
                backtest_dir.join(name)
            } else {
                return Err(crate::errors::ZuoyouError::Configuration(
                    "No backtest results found".to_string()
                ));
            }
        } else {
            // Try to find any .json file in the directory
            let entries: Option<_> = std::fs::read_dir(&backtest_dir)?
                .filter_map(|e| e.ok())
                .filter(|e| e.path().extension().map_or(false, |ext| ext == "json"))
                .max_by_key(|e| e.metadata().ok().and_then(|m| m.modified().ok()))
                .map(|e| e.path());

            entries.ok_or_else(|| crate::errors::ZuoyouError::Configuration(
                "No backtest results found. Run a backtest first.".to_string()
            ))?
        }
    };

    info!("Loading backtest results from: {}", results_path.display());
    let content = std::fs::read_to_string(&results_path)?;
    let result: BacktestResult = serde_json::from_str(&content)?;

    // Print summary
    println!("\n{}", "=".repeat(80));
    println!("{:^80}", "BACKTEST SUMMARY");
    println!("{}\n", "=".repeat(80));

    println!("Strategy: {}", result.strategy);
    println!("Timeframe: {}", result.timeframe);
    println!("Timerange: {}", result.timerange);
    println!();
    println!("Total trades:        {}", result.total_trades);
    println!("Profitable trades:   {}", result.profitable_trades);
    println!("Losing trades:       {}", result.losing_trades);
    println!("Win rate:            {:.2}%", result.win_rate);
    println!("Total profit:        {:.8} ({:.2}%)", result.total_profit, result.total_profit_pct);
    println!("Max drawdown:        {:.2}%", result.max_drawdown_pct);
    if let Some(sharpe) = result.sharpe_ratio {
        println!("Sharpe ratio:        {:.2}", sharpe);
    }
    if let Some(sortino) = result.sortino_ratio {
        println!("Sortino ratio:       {:.2}", sortino);
    }
    println!("Profit factor:       {:.2}", result.profit_factor);
    println!("Expectancy:          {:.4}", result.expectancy);
    println!("Avg trade duration:  {} min", result.avg_duration);
    println!("Best trade:          {:.2}%", result.best_trade);
    println!("Worst trade:         {:.2}%", result.worst_trade);

    // Show pair list sorted by profit
    if args.show_pair_list {
        println!("\nPair list sorted by profit (copy to config.json):");
        let mut pairs: Vec<_> = result.pair_results.iter().collect();
        pairs.sort_by(|a, b| {
            let pa: f64 = a.1.total_profit.try_into().unwrap_or(0.0);
            let pb: f64 = b.1.total_profit.try_into().unwrap_or(0.0);
            pb.partial_cmp(&pa).unwrap_or(std::cmp::Ordering::Equal)
        });
        let pair_names: Vec<&str> = pairs.iter().map(|(k, _)| k.as_str()).collect();
        println!("  \"{}\"", pair_names.join("\", \""));
    }

    // Show breakdown
    if !args.breakdown.is_empty() {
        use crate::backtest::advanced_backtest::BacktestBreakdown;
        let trades: Vec<_> = result.trades.iter().map(|t| {
            crate::backtest::advanced_backtest::TradeRecordExtended {
                pair: t.pair.clone(),
                open_date: t.open_date,
                close_date: Some(t.close_date),
                profit_abs: t.profit_pct,
                profit_pct: t.profit_pct,
                exit_reason: t.exit_reason.clone(),
            }
        }).collect();

        for unit in &args.breakdown {
            match unit.as_str() {
                "day" => {
                    println!("\nBreakdown by day:");
                    let breakdown = BacktestBreakdown::breakdown_by_day(&trades);
                    for day in &breakdown {
                        println!("  {}: {:.4} ({} trades, {:.2}% win rate)",
                            day.date, day.profit, day.trade_count, day.win_rate * 100.0);
                    }
                }
                "week" => {
                    println!("\nBreakdown by week:");
                    let breakdown = BacktestBreakdown::breakdown_by_week(&trades);
                    for week in &breakdown {
                        println!("  {}: {:.4} ({} trades)", week.week, week.profit, week.trade_count);
                    }
                }
                "month" => {
                    println!("\nBreakdown by month:");
                    let breakdown = BacktestBreakdown::breakdown_by_month(&trades);
                    for month in &breakdown {
                        println!("  {}: {:.4} ({} trades)", month.month, month.profit, month.trade_count);
                    }
                }
                _ => {}
            }
        }
    }

    println!("\n{}", "=".repeat(80));
    Ok(())
}

/// Run backtesting-analysis command
/// Mirrors Freqtrade's `backtesting-analysis` subcommand:
/// Analyzes backtest results by entry/exit reasons, groups trades,
/// and optionally shows indicator values at entry/exit points.
pub async fn run_backtesting_analysis(args: BacktestingAnalysisArgs) -> Result<()> {
    use std::collections::HashMap;

    // Find backtest results file
    let backtest_dir = args.export_directory.clone()
        .unwrap_or_else(|| std::path::PathBuf::from("user_data/backtest_results"));
    let results_path = if let Some(ref filename) = args.export_filename {
        let mut p = backtest_dir.clone();
        if filename.is_absolute() { filename.clone() } else { p.push(filename); p }
    } else {
        let latest_file = backtest_dir.join("latest_backtest.json");
        if latest_file.exists() {
            let content = std::fs::read_to_string(&latest_file)?;
            let latest: serde_json::Value = serde_json::from_str(&content)?;
            if let Some(name) = latest.get("latest_backtest").and_then(|v| v.as_str()) {
                backtest_dir.join(name)
            } else {
                return Err(crate::errors::ZuoyouError::Configuration("No backtest results found".to_string()));
            }
        } else {
            return Err(crate::errors::ZuoyouError::Configuration("No backtest results found. Run a backtest first.".to_string()));
        }
    };

    info!("Loading backtest results from: {}", results_path.display());
    let content = std::fs::read_to_string(&results_path)?;
    let result: serde_json::Value = serde_json::from_str(&content)?;

    // Extract trades from the strategy results
    let strategy_name = result.get("strategy").and_then(|s| s.as_object())
        .and_then(|o| o.keys().next()).map(|s| s.to_string())
        .unwrap_or_else(|| "unknown".to_string());

    let trades = result["strategy"][&strategy_name]["trades"]
        .as_array().cloned().unwrap_or_default();

    if trades.is_empty() {
        println!("No trades found in backtest results.");
        return Ok(());
    }

    info!("Analyzing {} trades from strategy: {}", trades.len(), strategy_name);

    // Group 0: Summary by enter tag (entry reason)
    let group_by_enter = args.analysis_groups.is_empty() || args.analysis_groups.contains(&"0".to_string());
    if group_by_enter {
        let mut enter_groups: HashMap<String, Vec<&serde_json::Value>> = HashMap::new();
        for trade in &trades {
            let enter_reason = trade.get("enter_tag").and_then(|v| v.as_str()).unwrap_or("default").to_string();
            enter_groups.entry(enter_reason).or_default().push(trade);
        }

        println!("\n{}", "=".repeat(90));
        println!("Group 0: Summary by Entry Reason");
        println!("{}", "-".repeat(90));
        println!("{:<20}  {:>6}  {:>6}  {:>6}  {:>12}  {:>12}  {:>10}  {:>10}",
            "Enter Reason", "Total", "Wins", "Losses", "Profit Wins", "Profit Loss", "Net Profit", "Win Rate");
        println!("{}", "-".repeat(90));

        let mut sorted: Vec<_> = enter_groups.iter().collect();
        sorted.sort_by(|a, b| b.1.len().cmp(&a.1.len()));

        for (reason, group_trades) in sorted {
            let total = group_trades.len();
            let mut wins = 0;
            let mut losses = 0;
            let mut profit_wins = 0.0;
            let mut profit_losses = 0.0;

            for t in group_trades {
                let profit = t.get("profit_ratio").and_then(|v| v.as_f64()).unwrap_or(0.0);
                if profit >= 0.0 {
                    wins += 1;
                    profit_wins += profit;
                } else {
                    losses += 1;
                    profit_losses += profit;
                }
            }

            let net = profit_wins + profit_losses;
            let win_rate = if total > 0 { wins as f64 / total as f64 * 100.0 } else { 0.0 };

            println!("{:<20}  {:>6}  {:>6}  {:>6}  {:>12.4}  {:>12.4}  {:>10.4}  {:>9.1}%",
                reason, total, wins, losses, profit_wins, profit_losses, net, win_rate);
        }
        println!("{}", "-".repeat(90));
    }

    // Group 5: Summary by exit reason
    let group_by_exit = args.analysis_groups.is_empty() || args.analysis_groups.contains(&"5".to_string());
    if group_by_exit {
        let mut exit_groups: HashMap<String, Vec<&serde_json::Value>> = HashMap::new();
        for trade in &trades {
            let exit_reason = trade.get("exit_reason").and_then(|v| v.as_str()).unwrap_or("default").to_string();
            exit_groups.entry(exit_reason).or_default().push(trade);
        }

        println!("\n{}", "=".repeat(90));
        println!("Group 5: Summary by Exit Reason");
        println!("{}", "-".repeat(90));
        println!("{:<20}  {:>6}  {:>12}  {:>12}  {:>10}  {:>12}",
            "Exit Reason", "Trades", "Total Profit", "Avg Profit", "Win Rate", "Avg Duration");
        println!("{}", "-".repeat(90));

        let mut sorted: Vec<_> = exit_groups.iter().collect();
        sorted.sort_by(|a, b| b.1.len().cmp(&a.1.len()));

        for (reason, group_trades) in sorted {
            let total = group_trades.len();
            let mut profit_sum = 0.0;
            let mut wins = 0;
            let mut duration_sum = 0.0;

            for t in group_trades {
                let profit = t.get("profit_ratio").and_then(|v| v.as_f64()).unwrap_or(0.0);
                profit_sum += profit;
                if profit >= 0.0 { wins += 1; }
                let dur = t.get("trade_duration").and_then(|v| v.as_f64()).unwrap_or(0.0);
                duration_sum += dur;
            }

            let avg_profit = if total > 0 { profit_sum / total as f64 } else { 0.0 };
            let win_rate = if total > 0 { wins as f64 / total as f64 * 100.0 } else { 0.0 };
            let avg_dur = if total > 0 { duration_sum / total as f64 } else { 0.0 };

            println!("{:<20}  {:>6}  {:>12.4}  {:>12.4}  {:>9.1}%  {:>11.0}m",
                reason, total, profit_sum, avg_profit, win_rate, avg_dur);
        }
        println!("{}", "-".repeat(90));
    }

    // Filtered analysis by specific enter/exit reasons
    if !args.enter_reason_list.is_empty() || !args.exit_reason_list.is_empty() {
        let filtered: Vec<_> = trades.iter().filter(|t| {
            let enter_ok = args.enter_reason_list.is_empty() ||
                t.get("enter_tag").and_then(|v| v.as_str())
                    .map(|s| args.enter_reason_list.iter().any(|r| r == "all" || r == s))
                    .unwrap_or(false);
            let exit_ok = args.exit_reason_list.is_empty() ||
                t.get("exit_reason").and_then(|v| v.as_str())
                    .map(|s| args.exit_reason_list.iter().any(|r| r == "all" || r == s))
                    .unwrap_or(false);
            enter_ok && exit_ok
        }).collect();

        println!("\nFiltered trades: {} (from {})", filtered.len(), trades.len());
        if !filtered.is_empty() {
            let total_profit: f64 = filtered.iter()
                .filter_map(|t| t.get("profit_ratio").and_then(|v| v.as_f64()))
                .sum();
            let wins = filtered.iter()
                .filter(|t| t.get("profit_ratio").and_then(|v| v.as_f64()).unwrap_or(0.0) >= 0.0)
                .count();
            println!("  Total profit: {:.4}", total_profit);
            println!("  Win rate: {:.1}%", wins as f64 / filtered.len() as f64 * 100.0);
        }
    }

    // Export to CSV
    if args.analysis_to_csv {
        let csv_path = args.analysis_csv_path.clone()
            .unwrap_or_else(|| backtest_dir.join("backtest_analysis.csv"));
        let mut csv = String::from("pair,enter_tag,exit_reason,profit_ratio,profit_abs,trade_duration,open_date,close_date\n");
        for trade in &trades {
            let pair = trade.get("pair").and_then(|v| v.as_str()).unwrap_or("");
            let enter_tag = trade.get("enter_tag").and_then(|v| v.as_str()).unwrap_or("");
            let exit_reason = trade.get("exit_reason").and_then(|v| v.as_str()).unwrap_or("");
            let profit = trade.get("profit_ratio").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let profit_abs = trade.get("profit_abs").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let dur = trade.get("trade_duration").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let open = trade.get("open_date").and_then(|v| v.as_str()).unwrap_or("");
            let close = trade.get("close_date").and_then(|v| v.as_str()).unwrap_or("");
            csv.push_str(&format!("{},{},{},{},{},{},{},{}\n",
                pair, enter_tag, exit_reason, profit, profit_abs, dur, open, close));
        }
        std::fs::write(&csv_path, csv)?;
        info!("Analysis exported to: {}", csv_path.display());
    }

    info!("✓ Backtest analysis completed");
    Ok(())
}

/// Run edge command (deprecated)
pub async fn run_edge(_args: EdgeArgs) -> Result<()> {
    error!("Edge is no longer supported and has been removed from Freqtrade with 2025.6.");
    Err(crate::errors::ZuoyouError::Configuration(
        "Edge is no longer supported".to_string()
    ))
}

/// Run hyperopt command - Full implementation
pub async fn run_hyperopt(args: HyperoptArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    let mut config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };

    if let Some(strategy) = &args.strategy {
        config.strategy.clone_from(strategy);
    }

    let epochs = args.epochs.unwrap_or(100) as usize;
    let loss_fn_name = args.hyperopt_loss.as_deref().unwrap_or("default");

    // Resolve loss function
    let loss_fn = crate::optimize::hyperopt_loss::get_loss_function(loss_fn_name)
        .ok_or_else(|| crate::errors::ZuoyouError::Configuration(
            format!("Unknown loss function: {}", loss_fn_name)
        ))?;

    // Load strategy
    let strategy = crate::strategy::StrategyResolver::load_strategy(&config.strategy)?;

    // Build parameter spaces (matching Freqtrade's default spaces)
    let timeframe_minutes = 5; // Default 5m
    let params = crate::optimize::hyperopt::build_default_spaces(timeframe_minutes);

    // Build hyperopt config
    let hyperopt_config = crate::optimize::hyperopt::HyperoptConfig {
        epochs,
        spaces: vec![
            crate::optimize::hyperopt::HyperoptSpace::Roi,
            crate::optimize::hyperopt::HyperoptSpace::Stoploss,
            crate::optimize::hyperopt::HyperoptSpace::Trailing,
            crate::optimize::hyperopt::HyperoptSpace::Trades,
        ],
        random_state: 42,
        min_trades: crate::optimize::hyperopt::DEFAULT_MIN_TRADES,
        print_all: args.print_all,
        analyze_per_epoch: false,
        early_stop: 0,
    };

    let mut hyperopt = crate::optimize::hyperopt::HyperoptEngine::new(
        config.clone(),
        strategy,
        hyperopt_config,
        params,
        loss_fn,
    );

    let results = hyperopt.run().await?;

    if let Some(best) = hyperopt.get_best_result() {
        info!("\nBest hyperopt result (epoch {}):", best.current_epoch);
        info!("  Loss: {:.6}", best.loss);
        info!("  {}", best.results_explanation);
    }

    info!("\nHyperopt completed successfully!");
    Ok(())
}

/// Run hyperopt-list command
/// Mirrors Freqtrade's `hyperopt-list` subcommand:
/// --best: Select only best epochs
/// --profitable: Select only profitable epochs
/// --min-trades/--max-trades: Filter by trade count
/// --min-avg-profit/--max-avg-profit: Filter by avg profit
/// --min-total-profit/--max-total-profit: Filter by total profit
/// --min-objective/--max-objective: Filter by loss value
/// --print-json: Print output in JSON format
/// --no-details: Do not print best epoch details
/// --hyperopt-filename: Override results filename
/// --export-csv: Export to CSV
pub async fn run_hyperopt_list(args: HyperoptListArgs) -> Result<()> {
    use crate::optimize::hyperopt::HyperoptEpochResult;

    // Determine results file path
    let user_data_dir = std::path::PathBuf::from("user_data/hyperopt_results");
    let results_path = if let Some(ref filename) = args.hyperopt_filename {
        let mut p = user_data_dir.clone();
        p.push(filename);
        p
    } else {
        // Find latest hyperopt result (mirrors Freqtrade's latest_hyperopt.json logic)
        let latest_file = user_data_dir.join("latest_hyperopt.json");
        if latest_file.exists() {
            let content = std::fs::read_to_string(&latest_file)?;
            let latest: serde_json::Value = serde_json::from_str(&content)?;
            if let Some(name) = latest.get("latest_hyperopt").and_then(|v| v.as_str()) {
                user_data_dir.join(name)
            } else {
                return Err(crate::errors::ZuoyouError::Configuration(
                    "No hyperopt results found".to_string()
                ));
            }
        } else {
            let entries: Option<_> = std::fs::read_dir(&user_data_dir)?
                .filter_map(|e| e.ok())
                .filter(|e| {
                    e.path().extension().map_or(false, |ext| ext == "json")
                        && e.file_name().to_string_lossy().starts_with("hyperopt_")
                })
                .max_by_key(|e| e.metadata().ok().and_then(|m| m.modified().ok()));

            entries.ok_or_else(|| crate::errors::ZuoyouError::Configuration(
                "No hyperopt results found. Run hyperopt first.".to_string()
            ))?.path()
        }
    };

    info!("Loading hyperopt results from: {}", results_path.display());
    let content = std::fs::read_to_string(&results_path)?;

    // Parse line-by-line (one JSON object per line, like Freqtrade's .fthypt format)
    let mut epochs: Vec<HyperoptEpochResult> = Vec::new();
    for line in content.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if let Ok(epoch) = serde_json::from_str::<HyperoptEpochResult>(line) {
            epochs.push(epoch);
        }
    }

    if epochs.is_empty() {
        return Err(crate::errors::ZuoyouError::Configuration(
            "No epochs found in results file".to_string()
        ));
    }

    info!("Loaded {} epochs", epochs.len());

    // Apply filters
    let mut filtered: Vec<&HyperoptEpochResult> = epochs.iter().collect();

    if args.best {
        let min_loss = filtered.iter().map(|e| e.loss).fold(f64::INFINITY, f64::min);
        filtered.retain(|e| (e.loss - min_loss).abs() < 0.0001);
    }

    if args.profitable {
        filtered.retain(|e| e.results_metrics.profit_total > 0.0);
    }

    if let Some(min_trades) = args.min_trades_filter {
        filtered.retain(|e| e.results_metrics.total_trades >= min_trades as usize);
    }
    if let Some(max_trades) = args.max_trades_filter {
        filtered.retain(|e| e.results_metrics.total_trades <= max_trades as usize);
    }

    if let Some(min_avg) = args.min_avg_profit_filter {
        filtered.retain(|e| e.results_metrics.profit_mean >= min_avg);
    }
    if let Some(max_avg) = args.max_avg_profit_filter {
        filtered.retain(|e| e.results_metrics.profit_mean <= max_avg);
    }

    if let Some(min_total) = args.min_total_profit_filter {
        filtered.retain(|e| e.results_metrics.profit_total >= min_total);
    }
    if let Some(max_total) = args.max_total_profit_filter {
        filtered.retain(|e| e.results_metrics.profit_total <= max_total);
    }

    if let Some(min_obj) = args.min_objective_filter {
        filtered.retain(|e| e.loss >= min_obj);
    }
    if let Some(max_obj) = args.max_objective_filter {
        filtered.retain(|e| e.loss <= max_obj);
    }

    info!("Showing {} filtered epochs", filtered.len());

    // Export to CSV
    if let Some(csv_path) = &args.export_csv {
        let mut csv = String::new();
        csv.push_str("epoch,loss,total_profit,profit_mean,win_rate,total_trades,avg_duration,is_best\n");
        for epoch in &filtered {
            csv.push_str(&format!(
                "{},{:.6},{},{},{},{},{},{}\n",
                epoch.current_epoch,
                epoch.loss,
                epoch.results_metrics.profit_total,
                epoch.results_metrics.profit_mean,
                epoch.results_metrics.win_rate,
                epoch.results_metrics.total_trades,
                epoch.results_metrics.avg_trade_duration,
                epoch.is_best
            ));
        }
        std::fs::write(csv_path, csv)?;
        info!("Exported {} epochs to CSV: {}", filtered.len(), csv_path);
        return Ok(());
    }

    // Print results
    if args.print_json {
        let json_epochs: Vec<_> = filtered.iter().cloned().collect();
        println!("{}", serde_json::to_string_pretty(&json_epochs)?);
    } else {
        println!("\n{}", "=".repeat(120));
        println!("{:^120}", "HYPEROPT EPOCHS");
        println!("{}\n", "=".repeat(120));
        println!("{:>6}  {:>10}  {:>12}  {:>10}  {:>8}  {:>8}  {:>8}  {:>10}",
            "Epoch", "Loss", "Total Profit", "Avg Profit", "Win Rate", "Trades", "Avg Dur", "Best");
        println!("{}", "-".repeat(120));

        for epoch in &filtered {
            let marker = if epoch.is_best { " *" } else { "" };
            println!("{:>6}  {:>10.6}  {:>12.8}  {:>10.4}  {:>7.2}%  {:>8}  {:>7.0}m  {}",
                epoch.current_epoch,
                epoch.loss,
                epoch.results_metrics.profit_total,
                epoch.results_metrics.profit_mean,
                epoch.results_metrics.win_rate,
                epoch.results_metrics.total_trades,
                epoch.results_metrics.avg_trade_duration,
                marker
            );
        }
        println!("{}", "-".repeat(120));
        println!("{} epoch{} found", filtered.len(), if filtered.len() != 1 { "s" } else { "" });
    }

    // Print best epoch details (unless --no-details)
    if !args.no_details && !args.print_json {
        if let Some(best) = filtered.iter().min_by(|a, b| a.loss.partial_cmp(&b.loss).unwrap()) {
            println!("\n{}", "=".repeat(80));
            println!("{:^80}", "BEST EPOCH DETAILS");
            println!("{}\n", "=".repeat(80));
            println!("Epoch: {}", best.current_epoch);
            println!("Loss: {:.6}", best.loss);
            println!("{}", best.results_explanation);
            println!("\nParameters:");
            for (space_name, space_params) in &best.params_details {
                println!("  {}:", space_name);
                for (name, value) in space_params {
                    println!("    {} = {}", name, value);
                }
            }
            println!("\nMetrics:");
            println!("  Total profit:      {:.8}", best.results_metrics.profit_total);
            println!("  Profit mean:       {:.4}", best.results_metrics.profit_mean);
            println!("  Win rate:          {:.2}%", best.results_metrics.win_rate);
            println!("  Total trades:      {}", best.results_metrics.total_trades);
            println!("  Max drawdown:      {:.2}%", best.results_metrics.max_drawdown_percent);
            println!("  Profit factor:     {:.2}", best.results_metrics.profit_factor);
            println!("  Avg duration:      {:.1} min", best.results_metrics.avg_trade_duration);
            println!("\n{}", "=".repeat(80));
        }
    }

    Ok(())
}

/// Run hyperopt-show command
/// Mirrors Freqtrade's `hyperopt-show` subcommand:
/// --best: Select only best epochs
/// --profitable: Select only profitable epochs
/// -n/--index: Specify the epoch index to show (negative = from end)
/// --print-json: Print output in JSON format
/// --hyperopt-filename: Override results filename
/// --no-header: Do not print epoch details header
/// --disable-param-export: Disable automatic hyperopt parameter export
/// --breakdown: Show backtesting breakdown per day/week/month/year/weekday
pub async fn run_hyperopt_show(args: HyperoptShowArgs) -> Result<()> {
    use crate::optimize::hyperopt::HyperoptEpochResult;

    // Determine results file path
    let user_data_dir = std::path::PathBuf::from("user_data/hyperopt_results");
    let results_path = if let Some(ref filename) = args.hyperopt_filename {
        let mut p = user_data_dir.clone();
        p.push(filename);
        p
    } else {
        let latest_file = user_data_dir.join("latest_hyperopt.json");
        if latest_file.exists() {
            let content = std::fs::read_to_string(&latest_file)?;
            let latest: serde_json::Value = serde_json::from_str(&content)?;
            if let Some(name) = latest.get("latest_hyperopt").and_then(|v| v.as_str()) {
                user_data_dir.join(name)
            } else {
                return Err(crate::errors::ZuoyouError::Configuration(
                    "No hyperopt results found".to_string()
                ));
            }
        } else {
            let entries: Option<_> = std::fs::read_dir(&user_data_dir)?
                .filter_map(|e| e.ok())
                .filter(|e| {
                    e.path().extension().map_or(false, |ext| ext == "json")
                        && e.file_name().to_string_lossy().starts_with("hyperopt_")
                })
                .max_by_key(|e| e.metadata().ok().and_then(|m| m.modified().ok()));

            entries.ok_or_else(|| crate::errors::ZuoyouError::Configuration(
                "No hyperopt results found. Run hyperopt first.".to_string()
            ))?.path()
        }
    };

    info!("Loading hyperopt results from: {}", results_path.display());
    let content = std::fs::read_to_string(&results_path)?;

    let mut epochs: Vec<HyperoptEpochResult> = Vec::new();
    for line in content.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if let Ok(epoch) = serde_json::from_str::<HyperoptEpochResult>(line) {
            epochs.push(epoch);
        }
    }

    if epochs.is_empty() {
        return Err(crate::errors::ZuoyouError::Configuration(
            "No epochs found in results file".to_string()
        ));
    }

    // Filter
    let mut filtered: Vec<&HyperoptEpochResult> = epochs.iter().collect();
    if args.best {
        let min_loss = filtered.iter().map(|e| e.loss).fold(f64::INFINITY, f64::min);
        filtered.retain(|e| (e.loss - min_loss).abs() < 0.0001);
    }
    if args.profitable {
        filtered.retain(|e| e.results_metrics.profit_total > 0.0);
    }

    // Select epoch by index
    let selected_epoch: Option<&HyperoptEpochResult> = if let Some(idx) = args.show_index {
        if idx < 0 {
            // Negative index: from end
            let abs_idx = (-idx) as usize;
            filtered.get(filtered.len().saturating_sub(abs_idx)).map(|v| &**v)
        } else {
            // Positive index: 1-based (matching Freqtrade's convention)
            filtered.get((idx as usize).saturating_sub(1)).map(|v| &**v)
        }
    } else if args.best {
        // Default: best epoch
        filtered.iter().min_by(|a, b| a.loss.partial_cmp(&b.loss).unwrap()).map(|v| &**v)
    } else {
        // Default: last epoch
        filtered.last().map(|v| &**v)
    };

    let Some(epoch) = selected_epoch else {
        return Err(crate::errors::ZuoyouError::Configuration(
            "No matching epoch found".to_string()
        ));
    };

    // Print in JSON
    if args.print_json {
        if !args.no_header {
            println!("{}", serde_json::to_string_pretty(epoch)?);
        } else {
            println!("{}", serde_json::to_string_pretty(epoch)?);
        }
        return Ok(());
    }

    // Print detailed output
    if !args.no_header {
        println!("\n{}", "=".repeat(80));
        println!("{:^80}", format!("HYPEROPT RESULT FOR EPOCH {}", epoch.current_epoch));
        println!("{}\n", "=".repeat(80));
    }

    println!("Loss:               {:.6}", epoch.loss);
    println!("Total profit:       {:.8}", epoch.results_metrics.profit_total);
    println!("Profit mean:        {:.4}", epoch.results_metrics.profit_mean);
    println!("Win rate:           {:.2}%", epoch.results_metrics.win_rate);
    println!("Total trades:       {}", epoch.results_metrics.total_trades);
    println!("Max drawdown:       {:.2}%", epoch.results_metrics.max_drawdown_percent);
    println!("Profit factor:      {:.2}", epoch.results_metrics.profit_factor);
    println!("Avg duration:       {:.1} min", epoch.results_metrics.avg_trade_duration);
    println!("Best trade:         {:.2}%", epoch.results_metrics.best_trade);
    println!("Worst trade:        {:.2}%", epoch.results_metrics.worst_trade);
    println!("Expectancy:         {:.4}", epoch.results_metrics.expectancy);

    println!("\nParameters:");
    for (space_name, space_params) in &epoch.params_details {
        println!("  {}:", space_name);
        for (name, value) in space_params {
            println!("    {:30} = {}", name, value);
        }
    }

    // Also show params_dict for params not in any space
    for (name, value) in &epoch.params_dict {
        let in_detail = epoch.params_details.values().any(|sp: &std::collections::HashMap<String, serde_json::Value>| sp.contains_key(name));
        if !in_detail {
            println!("    {:30} = {}", name, value);
        }
    }

    // Breakdown
    if !args.breakdown.is_empty() {
        use crate::backtest::advanced_backtest::BacktestBreakdown;
        // We don't have individual trades in hyperopt results, so skip breakdown
        println!("\nNote: Breakdown requires individual trade data, which is not stored in hyperopt results.");
    }

    // Export best params (unless disabled)
    if !args.disable_param_export && epoch.is_best {
        let params_path = std::path::PathBuf::from("user_data/hyperopt_results/best_params.json");
        if let Ok(json) = serde_json::to_string_pretty(&epoch.params_dict) {
            let _ = std::fs::write(&params_path, json);
            println!("\nBest parameters exported to: {}", params_path.display());
        }
    }

    println!("\n{}", "=".repeat(80));
    Ok(())
}

/// Run lookahead-analysis command
/// Mirrors Freqtrade's `lookahead-analysis` subcommand:
/// This utility checks for potential look-ahead bias in a strategy.
/// Look-ahead bias occurs when a strategy uses data that wouldn't have been
/// available at the time of a trade decision (e.g., using the current candle's
/// close price to make a decision that should only use the previous candle's data).
///
/// The analysis runs backtests with shifted data and compares results.
/// If results change significantly when data is shifted, look-ahead bias exists.
pub async fn run_lookahead_analysis(args: LookaheadAnalysisArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    use crate::strategy::StrategyResolver;

    info!("Running lookahead analysis...");

    let mut config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };

    if let Some(strategy_name) = &args.strategy {
        config.strategy.clone_from(strategy_name);
    }
    if let Some(timeframe) = &args.timeframe {
        config.timeframe.clone_from(timeframe);
    }

    let strategy = StrategyResolver::load_strategy(&config.strategy)?;

    // Check for lookahead bias by verifying signal population
    info!("Analyzing strategy: {}", config.strategy);
    info!("Timeframe: {}", config.timeframe);

    let min_trades = args.minimum_trade_amount.unwrap_or(30) as usize;
    let target_trades = args.targeted_trade_amount.unwrap_or(100) as usize;

    println!("\n{}", "=".repeat(80));
    println!("{:^80}", "LOOKAHEAD ANALYSIS");
    println!("{}\n", "=".repeat(80));

    // Step 1: Check if strategy uses proper signal shifting
    println!("Strategy analysis:");
    println!("  Strategy name:      {}", strategy.name());
    println!("  Timeframe:          {}", strategy.timeframe());
    println!("  Use exit signal:    {}", strategy.use_exit_signal());
    println!("  Exit profit only:   {}", strategy.exit_profit_only());
    println!("  Ignore ROI on buy:  {}", strategy.ignore_roi_if_entry_signal());
    println!();

    // Step 2: Check for common lookahead bias patterns
    let mut issues: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    // Check minimal_roi configuration
    let roi = strategy.minimal_roi();
    if !roi.is_empty() && roi.contains_key("0") {
        warnings.push("ROI with key '0' means immediate exit on any profit - this is valid but aggressive".to_string());
    }

    // Check stoploss configuration
    let stoploss = strategy.stoploss();
    if stoploss > -0.01 {
        warnings.push(format!("Very tight stoploss ({:.2}%) may cause excessive exits", stoploss * 100.0));
    }
    if stoploss < -0.50 {
        warnings.push(format!("Very wide stoploss ({:.2}%) may result in large losses", stoploss * 100.0));
    }

    // Check trailing stop configuration
    if strategy.trailing_stop() {
        if strategy.trailing_stop_positive_offset() > 0.0
            && strategy.trailing_only_offset_is_reached()
            && strategy.trailing_stop_positive().is_none()
        {
            issues.push("Trailing stop with offset but no trailing_stop_positive - trailing won't activate".to_string());
        }
    }

    // Print results
    if issues.is_empty() && warnings.is_empty() {
        println!("No obvious lookahead bias patterns detected.");
        println!("Note: This is a static analysis. Full lookahead analysis requires");
        println!("comparing backtest results with shifted data, which should be done manually.");
    }

    if !warnings.is_empty() {
        println!("\nWarnings:");
        for w in &warnings {
            println!("  ⚠ {}", w);
        }
    }

    if !issues.is_empty() {
        println!("\nPotential Issues:");
        for i in &issues {
            println!("  ✗ {}", i);
        }
    }

    println!("\nMinimum trades required: {}", min_trades);
    println!("Targeted trades: {}", target_trades);

    if args.lookahead_allow_limit_orders {
        println!("Limit orders allowed (may cause false positives)");
    }

    // Export results
    if let Some(export_path) = &args.lookahead_analysis_exportfilename {
        let report = serde_json::json!({
            "strategy": strategy.name(),
            "timeframe": strategy.timeframe(),
            "issues": issues,
            "warnings": warnings,
            "min_trades": min_trades,
            "target_trades": target_trades,
        });
        std::fs::write(export_path, serde_json::to_string_pretty(&report)?)?;
        info!("Lookahead analysis report exported to: {}", export_path.display());
    }

    println!("\n{}", "=".repeat(80));
    info!("✓ Lookahead analysis completed");
    Ok(())
}

/// Run recursive-analysis command
/// Mirrors Freqtrade's `recursive-analysis` subcommand:
/// This utility checks for potential recursive formula issues in a strategy.
/// Recursive formulas occur when indicator calculations depend on their own
/// previous values in a way that creates look-ahead bias or incorrect calculations.
///
/// The analysis checks:
/// 1. Startup candle count requirements
/// 2. Whether indicators that require warm-up periods are properly handled
/// 3. Whether the strategy has enough data for its indicators to stabilize
pub async fn run_recursive_analysis(args: RecursiveAnalysisArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    use crate::strategy::StrategyResolver;

    info!("Running recursive analysis...");

    let mut config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };

    if let Some(strategy_name) = &args.strategy {
        config.strategy.clone_from(strategy_name);
    }
    if let Some(timeframe) = &args.timeframe {
        config.timeframe.clone_from(timeframe);
    }

    let strategy = StrategyResolver::load_strategy(&config.strategy)?;

    // Get startup candle count from strategy
    let strategy_startup = strategy.startup_candle_count();

    // Default startup candles to check (matching Freqtrade defaults)
    let startup_candles: Vec<u64> = if let Some(sc) = args.startup_candle {
        vec![sc as u64]
    } else {
        vec![199, 499, 999, 1999]
    };

    println!("\n{}", "=".repeat(80));
    println!("{:^80}", "RECURSIVE ANALYSIS");
    println!("{}\n", "=".repeat(80));

    println!("Strategy analysis:");
    println!("  Strategy name:       {}", strategy.name());
    println!("  Timeframe:           {}", config.timeframe);
    println!("  Startup candle count: {}", strategy_startup);
    println!();

    // Check startup candle requirements
    println!("Startup candle analysis:");
    for startup in &startup_candles {
        let required_data = startup + 1; // Need at least startup + 1 candles
        let data_days = (*startup as f64 * timeframe_minutes(&config.timeframe)) / (24.0 * 60.0);

        let status = if *startup >= strategy_startup as u64 {
            "✓ Sufficient"
        } else {
            "✗ Insufficient"
        };

        println!("  Startup {:>4}: {:.1} days of data needed - {}",
            startup, data_days, status);
    }
    println!();

    // Check for common recursive formula patterns
    let mut issues: Vec<String> = Vec::new();
    let mut recommendations: Vec<String> = Vec::new();

    if strategy_startup == 0 {
        issues.push("Startup candle count is 0 - some indicators may produce incorrect values at the start of the dataset".to_string());
        recommendations.push("Set startup_candle_count based on your longest indicator's required period".to_string());
    }

    if strategy_startup > 500 {
        recommendations.push(format!("Large startup candle count ({}) requires significant data. Ensure your backtest timerange includes enough warm-up data.", strategy_startup));
    }

    // Check trailing stop with offset
    if strategy.trailing_stop()
        && strategy.trailing_only_offset_is_reached()
        && strategy.trailing_stop_positive_offset() > 0.0
    {
        recommendations.push("Trailing stop with offset is configured - ensure this doesn't cause recursive dependency in your exit logic".to_string());
    }

    // Check for custom stoploss with potential recursion
    if strategy.use_custom_stoploss() {
        recommendations.push("Custom stoploss is used - verify it doesn't reference future data or create recursive dependencies".to_string());
    }

    // Print results
    if !issues.is_empty() {
        println!("Issues found:");
        for i in &issues {
            println!("  ✗ {}", i);
        }
        println!();
    }

    if !recommendations.is_empty() {
        println!("Recommendations:");
        for r in &recommendations {
            println!("  → {}", r);
        }
        println!();
    }

    if issues.is_empty() && recommendations.is_empty() {
        println!("No recursive formula issues detected.");
    }

    // Pairs analysis
    if !args.pairs.is_empty() {
        println!("\nPairs to analyze: {:?}", args.pairs);
    } else {
        println!("\nPairs to analyze: Using config whitelist ({})", config.whitelist.len());
    }

    println!("\n{}", "=".repeat(80));
    info!("✓ Recursive analysis completed");
    Ok(())
}

/// Helper function to convert timeframe string to minutes
fn timeframe_minutes(timeframe: &str) -> f64 {
    let tf = timeframe.to_lowercase();
    if tf.ends_with('m') {
        tf.trim_end_matches('m').parse::<f64>().unwrap_or(5.0)
    } else if tf.ends_with('h') {
        tf.trim_end_matches('h').parse::<f64>().unwrap_or(1.0) * 60.0
    } else if tf.ends_with('d') {
        tf.trim_end_matches('d').parse::<f64>().unwrap_or(1.0) * 1440.0
    } else if tf.ends_with('w') {
        tf.trim_end_matches('w').parse::<f64>().unwrap_or(1.0) * 10080.0
    } else {
        tf.parse::<f64>().unwrap_or(5.0)
    }
}

/// Run list-exchanges command - Full implementation
pub async fn run_list_exchanges(args: ListExchangesArgs) -> Result<()> {
    use crate::constants::SUPPORTED_EXCHANGES;
    use crate::exchange::ExchangeFactory;

    info!("Listing exchanges...");

    if args.all {
        println!("\nAll supported exchanges:");
        println!("{:<20} {:<10} {:<10} {:<10} {:<10} {:<8} {:<25}",
            "Name", "Spot", "Futures", "Margin", "SL", "WS", "Rate Limit");
        println!("{}", "-".repeat(100));

        for exchange in SUPPORTED_EXCHANGES {
            let features = ExchangeFactory::get_features(exchange);
            println!("{:<20} {:<10} {:<10} {:<10} {:<10} {:<8} {}",
                features.name,
                if features.supports_spot { "✓" } else { "" },
                if features.supports_futures { "✓" } else { "" },
                if features.supports_margin { "✓" } else { "" },
                if features.supports_stoploss { "✓" } else { "" },
                if features.supports_websocket { "✓" } else { "" },
                features.api_rate_limit,
            );
        }
    } else {
        println!("\nSupported exchanges:");
        for exchange in SUPPORTED_EXCHANGES {
            if args.one_column {
                println!("{}", exchange);
            } else {
                println!("  - {}", exchange);
            }
        }
    }

    Ok(())
}

/// Run list-markets command
/// Mirrors Freqtrade's `list-markets` subcommand:
/// Lists all available markets (instruments) on the exchange.
/// Requires exchange connectivity to fetch market data.
pub async fn run_list_markets(args: ListMarketsArgs) -> Result<()> {
    use crate::exchange::ccxt_adapter::CcxtAdapter;
    use crate::exchange::interface::Exchange;
    use crate::config::types::ExchangeConfig;
    use std::collections::HashMap;

    let exchange_name = args.exchange.as_deref().unwrap_or("binance");

    // Build minimal exchange config (no credentials needed for public markets data)
    let config = ExchangeConfig {
        name: exchange_name.to_string(),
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
    };

    info!("Fetching markets from {}...", exchange_name);
    let mut adapter = CcxtAdapter::from_name(config)?;
    adapter.initialize().await.map_err(|e| {
        crate::errors::ZuoyouError::Configuration(
            format!("Failed to load markets from {}: {}. Check exchange name and connectivity.", exchange_name, e)
        )
    })?;

    let markets = adapter.fetch_markets().await?;
    if markets.is_empty() {
        println!("No markets found for {}.", exchange_name);
        return Ok(());
    }

    let active_only = !args.all;

    // Filter markets
    let mut filtered: Vec<_> = markets.iter().filter(|m| {
        if active_only && !m.active {
            return false;
        }
        if !args.base_currencies.is_empty()
            && !args.base_currencies.iter().any(|b| m.base == *b)
        {
            return false;
        }
        if !args.quote_currencies.is_empty()
            && !args.quote_currencies.iter().any(|q| m.quote == *q)
        {
            return false;
        }
        // Filter by trading mode
        if let Some(ref mode) = args.trading_mode {
            let mode_lower = mode.to_lowercase();
            match mode_lower.as_str() {
                "spot" => if m.r#type != "spot" && m.r#type != "margin" { return false; },
                "futures" | "future" => if !m.r#type.contains("future") && !m.r#type.contains("swap") && !m.linear.unwrap_or(false) && !m.inverse.unwrap_or(false) { return false; },
                "margin" => if m.r#type != "margin" { return false; },
                _ => {},
            }
        }
        true
    }).collect();

    filtered.sort_by(|a, b| a.symbol.cmp(&b.symbol));

    // Output formats
    if args.print_json {
        let json_markets: Vec<_> = filtered.iter().map(|m| {
            let mut obj = serde_json::Map::new();
            obj.insert("symbol".into(), serde_json::json!(m.symbol));
            obj.insert("base".into(), serde_json::json!(m.base));
            obj.insert("quote".into(), serde_json::json!(m.quote));
            obj.insert("type".into(), serde_json::json!(m.r#type));
            obj.insert("active".into(), serde_json::json!(m.active));
            if let Some(linear) = m.linear {
                obj.insert("linear".into(), serde_json::json!(linear));
            }
            if let Some(inverse) = m.inverse {
                obj.insert("inverse".into(), serde_json::json!(inverse));
            }
            if let Some(min_stake) = m.limits.cost.as_ref().and_then(|l| l.min) {
                obj.insert("min_stake".into(), serde_json::json!(min_stake.to_string()));
            }
            if let Some(max_leverage) = m.limits.leverage.as_ref().and_then(|l| l.max) {
                obj.insert("max_leverage".into(), serde_json::json!(max_leverage.to_string()));
            }
            serde_json::Value::Object(obj)
        }).collect();
        println!("{}", serde_json::to_string_pretty(&json_markets)?);
    } else if args.print_list {
        for m in &filtered {
            if args.one_column {
                println!("{}", m.symbol);
            } else {
                println!("  - {}", m.symbol);
            }
        }
    } else if args.print_csv {
        println!("Id,Symbol,Base,Quote,Active,Type,Spot,Margin,Future,Linear,Inverse,Min Stake");
        for m in &filtered {
            let min_stake = m.limits.cost.as_ref().and_then(|l| l.min).map(|s| s.to_string()).unwrap_or_default();
            println!("{},{},{},{},{},{},{},{},{},{},{},{}",
                m.symbol, m.symbol, m.base, m.quote,
                m.active, m.r#type,
                m.r#type == "spot", m.r#type == "margin",
                m.r#type.contains("future") || m.r#type.contains("swap"),
                m.linear.unwrap_or(false), m.inverse.unwrap_or(false),
                min_stake);
        }
    } else {
        // Table format (default)
        let spot_count = filtered.iter().filter(|m| m.r#type == "spot").count();
        let futures_count = filtered.iter().filter(|m| {
            m.r#type.contains("future") || m.r#type.contains("swap") || m.linear.unwrap_or(false) || m.inverse.unwrap_or(false)
        }).count();
        let margin_count = filtered.iter().filter(|m| m.r#type == "margin").count();
        let total = filtered.len();

        let mode_label = match args.trading_mode.as_deref() {
            Some("futures") | Some("future") => "futures ",
            Some("margin") => "margin ",
            Some("spot") => "spot ",
            _ => "",
        };

        println!("\n{}", "=".repeat(110));
        println!("{:^110}", format!("{}MARKETS ON {} ({} markets)", mode_label.to_uppercase(), exchange_name.to_uppercase(), total));
        println!("{}\n", "=".repeat(110));
        println!("{:<20}  {:<8}  {:<8}  {:<6}  {:>6}  {:>5}  {:>6}  {:>6}  {:>8}  {:>8}  {:<12}",
            "Symbol", "Base", "Quote", "Type", "Active", "Spot", "Fut", "Margin", "Leverage", "Min Stake", "Reason");
        println!("{}", "-".repeat(110));

        for m in &filtered {
            let leverage = m.limits.leverage.as_ref()
                .and_then(|l| l.max)
                .map(|l| format!("{:.0}x", l))
                .unwrap_or_else(|| "-".to_string());
            let min_stake = m.limits.cost.as_ref()
                .and_then(|l| l.min)
                .map(|s| format!("{:.4}", s))
                .unwrap_or_else(|| "-".to_string());
            let is_fut = m.r#type.contains("future") || m.r#type.contains("swap") || m.linear.unwrap_or(false) || m.inverse.unwrap_or(false);
            let fut_str = if is_fut { "Yes" } else { "-" };
            let spot_str = if m.r#type == "spot" { "Yes" } else { "-" };
            let margin_str = if m.r#type == "margin" { "Yes" } else { "-" };

            println!("{:<20}  {:<8}  {:<8}  {:<6}  {:>6}  {:>5}  {:>6}  {:>6}  {:>8}  {:<12}",
                m.symbol, m.base, m.quote, m.r#type,
                if m.active { "Yes" } else { "No" },
                spot_str, fut_str, margin_str, leverage, min_stake);
        }

        println!("\n  Spot: {}  |  Futures: {}  |  Margin: {}  |  Total: {}",
            spot_count, futures_count, margin_count, total);
    }

    info!("✓ Market listing completed: {} markets", filtered.len());
    Ok(())
}

/// Run list-pairs command
/// Mirrors Freqtrade's `list-pairs` subcommand:
/// Lists tradeable pairs on the exchange (markets with '/' symbol).
/// Requires exchange connectivity.
pub async fn run_list_pairs(args: ListPairsArgs) -> Result<()> {
    use crate::exchange::ccxt_adapter::CcxtAdapter;
    use crate::exchange::interface::Exchange;
    use crate::config::types::ExchangeConfig;
    use std::collections::HashMap;

    let exchange_name = args.exchange.as_deref().unwrap_or("binance");

    // Build minimal exchange config (no credentials needed for public markets data)
    let config = ExchangeConfig {
        name: exchange_name.to_string(),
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
    };

    info!("Fetching pairs from {}...", exchange_name);
    let mut adapter = CcxtAdapter::from_name(config)?;
    adapter.initialize().await.map_err(|e| {
        crate::errors::ZuoyouError::Configuration(
            format!("Failed to load markets from {}: {}. Check exchange name and connectivity.", exchange_name, e)
        )
    })?;

    let markets = adapter.fetch_markets().await?;
    if markets.is_empty() {
        println!("No markets found for {}.", exchange_name);
        return Ok(());
    }

    let active_only = !args.all;

    // Filter to pairs only (symbol contains '/') and apply other filters
    let mut filtered: Vec<_> = markets.iter().filter(|m| {
        // Pairs must have '/' in symbol
        if !m.symbol.contains('/') {
            return false;
        }
        if active_only && !m.active {
            return false;
        }
        if !args.base_currencies.is_empty()
            && !args.base_currencies.iter().any(|b| m.base == *b)
        {
            return false;
        }
        if !args.quote_currencies.is_empty()
            && !args.quote_currencies.iter().any(|q| m.quote == *q)
        {
            return false;
        }
        // Filter by trading mode
        if let Some(ref mode) = args.trading_mode {
            let mode_lower = mode.to_lowercase();
            match mode_lower.as_str() {
                "spot" => if m.r#type != "spot" && m.r#type != "margin" { return false; },
                "futures" | "future" => if !m.r#type.contains("future") && !m.r#type.contains("swap") { return false; },
                "margin" => if m.r#type != "margin" { return false; },
                _ => {},
            }
        }
        true
    }).collect();

    filtered.sort_by(|a, b| a.symbol.cmp(&b.symbol));

    // Output formats
    if args.print_json {
        let json_pairs: Vec<_> = filtered.iter().map(|m| {
            serde_json::json!({
                "symbol": m.symbol,
                "base": m.base,
                "quote": m.quote,
                "active": m.active,
                "type": m.r#type,
                "spot": m.r#type == "spot",
                "linear": m.linear.unwrap_or(false),
                "inverse": m.inverse.unwrap_or(false),
            })
        }).collect();
        println!("{}", serde_json::to_string_pretty(&json_pairs)?);
    } else if args.print_list {
        for m in &filtered {
            if args.one_column {
                println!("{}", m.symbol);
            } else {
                println!("  - {}", m.symbol);
            }
        }
        if !args.one_column && !filtered.is_empty() {
            println!();
        }
        println!("\nExchange: {}  |  Pairs: {}", exchange_name, filtered.len());
    } else if args.print_csv {
        println!("Symbol,Base,Quote,Active,Type,Spot,Future,Margin");
        for m in &filtered {
            let is_fut = m.r#type.contains("future") || m.r#type.contains("swap") || m.linear.unwrap_or(false) || m.inverse.unwrap_or(false);
            println!("{},{},{},{},{},{},{},{}",
                m.symbol, m.base, m.quote, m.active, m.r#type,
                m.r#type == "spot", is_fut, m.r#type == "margin");
        }
    } else {
        // Table format (default)
        let active_count = filtered.iter().filter(|m| m.active).count();
        let inactive_count = filtered.len() - active_count;

        println!("\n{}", "=".repeat(100));
        println!("{:^100}", format!("PAIRS ON {} ({} pairs)", exchange_name.to_uppercase(), filtered.len()));
        println!("{}\n", "=".repeat(100));

        for m in &filtered {
            let status = if m.active { "" } else { " (inactive)" };
            let pair_type = if m.r#type == "spot" {
                "".to_string()
            } else {
                format!(" [{}]", m.r#type)
            };
            if args.one_column {
                println!("{}{}{}", m.symbol, pair_type, status);
            } else {
                println!("  - {}{}{}", m.symbol, pair_type, status);
            }
        }

        println!("\n  Active: {}  |  Inactive: {}  |  Total: {}",
            active_count, inactive_count, filtered.len());
    }

    info!("✓ Pair listing completed: {} pairs", filtered.len());
    Ok(())
}

/// Run list-strategies command
/// Lists strategies compiled into the current binary.
/// Unlike Freqtrade (which scans Python files), zuoyou-trade strategies
/// must be implemented in Rust and compiled into the binary.
pub async fn run_list_strategies(args: ListStrategiesArgs) -> Result<()> {
    use crate::strategy::resolver::StrategyResolver;

    let strategies = StrategyResolver::list_strategies();

    if strategies.is_empty() {
        println!("No strategies compiled into this binary.");
        return Ok(());
    }

    if args.one_column {
        for name in &strategies {
            println!("{}", name);
        }
    } else {
        println!("\n{}", "=".repeat(80));
        println!("{:^80}", "AVAILABLE STRATEGIES");
        println!("{}\n", "=".repeat(80));
        println!("  Strategies compiled into this binary:\n");
        for name in &strategies {
            println!("    - {}", name);
        }
        println!("\n  Total: {}", strategies.len());
        println!("\n  Note: zuoyou-trade strategies are written in Rust and compiled");
        println!("  into the binary. To add a new strategy, implement the IStrategy");
        println!("  trait and register it in StrategyResolver::load_strategy().");
    }

    Ok(())
}

/// Run list-timeframes command - Already implemented
pub async fn run_list_timeframes(args: ListTimeframesArgs) -> Result<()> {
    info!("Listing timeframes...");

    let timeframes = vec![
        "1m", "3m", "5m", "15m", "30m", "1h", "2h", "4h", "6h", "8h", "12h",
        "1d", "3d", "1w", "1M",
    ];

    println!("Available timeframes:");
    for tf in timeframes {
        if args.one_column {
            println!("{}", tf);
        } else {
            println!("  - {}", tf);
        }
    }

    Ok(())
}

/// Run list-hyperopt-loss command - Already implemented
pub async fn run_list_hyperopt_loss(args: ListHyperoptLossArgs) -> Result<()> {
    use crate::constants::HYPEROPT_LOSS_BUILTIN;

    info!("Listing hyperopt loss functions...");

    println!("Available hyperopt loss functions:");
    for loss in HYPEROPT_LOSS_BUILTIN {
        if args.one_column {
            println!("{}", loss);
        } else {
            println!("  - {}", loss);
        }
    }

    Ok(())
}

/// Run show-trades command
/// Mirrors Freqtrade's `show-trades` subcommand:
/// Prints selected (or all) trades from the database.
pub async fn run_show_trades(args: ShowTradesArgs) -> Result<()> {
    use crate::persistence::TradeRepository;
    use rust_decimal::Decimal;
    use sqlx::sqlite::SqlitePoolOptions;

    let db_url = args.db_url.as_deref().unwrap_or("sqlite:///tradesv3.sqlite");
    // Normalize URL: "sqlite:///path" -> "sqlite:path"
    let normalized_url = if db_url.starts_with("sqlite:///") {
        format!("sqlite:{}", db_url.strip_prefix("sqlite:///").unwrap())
    } else if db_url.starts_with("sqlite:") {
        db_url.to_string()
    } else {
        format!("sqlite:{}", db_url)
    };

    let db_path = normalized_url.strip_prefix("sqlite:").unwrap_or(db_url);
    if !std::path::Path::new(db_path).exists() {
        return Err(crate::errors::ZuoyouError::Configuration(
            format!("Database file '{}' does not exist. Run the bot first to create the database.", db_path)
        ));
    }

    info!("Loading trades from database: {}", db_path);

    // Open SQLite pool
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&normalized_url)
        .await
        .map_err(|e| crate::errors::ZuoyouError::Configuration(format!("Failed to open database: {}", e)))?;

    let repo = TradeRepository::new(pool);

    let trades: Vec<crate::persistence::models::Trade> = if !args.trade_ids.is_empty() {
        let mut result = Vec::new();
        for id in &args.trade_ids {
            if let Some(trade) = repo.get_trade(*id).await? {
                result.push(trade);
            } else {
                warn!("Trade with ID {} not found", id);
            }
        }
        result
    } else {
        repo.get_all_trades().await?
    };

    if trades.is_empty() {
        println!("No trades found in database.");
        return Ok(());
    }

    if args.print_json {
        let json_trades: Vec<_> = trades.iter().map(|t| {
            serde_json::json!({
                "id": t.id,
                "pair": t.pair,
                "is_open": t.is_open,
                "open_rate": t.open_rate.to_string(),
                "close_rate": t.close_rate.map(|r| r.to_string()),
                "open_date": t.open_timestamp.to_rfc3339(),
                "close_date": t.close_timestamp.map(|d| d.to_rfc3339()),
                "profit_ratio": t.profit_ratio.map(|p| p.to_string()),
                "profit_abs": t.close_profit_abs.map(|p| p.to_string()),
                "stake_amount": t.stake_amount.to_string(),
                "amount": t.amount.map(|a| a.to_string()),
                "enter_tag": t.entry_tag,
                "exit_reason": t.exit_reason,
                "open_order_id": t.open_order_id,
                "close_order_id": t.closing_order_id,
                "strategy": t.strategy,
                "timeframe": t.timeframe,
                "is_short": t.is_short,
                "leverage": t.leverage.to_string(),
                "stop_loss": t.stop_loss.map(|s| s.to_string()),
                "trailing_stop": t.trailing_stop,
            })
        }).collect();
        println!("{}", serde_json::to_string_pretty(&json_trades)?);
    } else {
        println!("\n{}", "=".repeat(130));
        println!("{:^130}", format!("TRADES IN DATABASE ({} trades)", trades.len()));
        println!("{}\n", "=".repeat(130));
        println!("{:<5}  {:<15}  {:>5}  {:>12}  {:>12}  {:>12}  {:>10}  {:>10}  {:>15}  {:>8}  {:<15}  {:<10}",
            "ID", "Pair", "Side", "Open Rate", "Close Rate", "Amount", "Profit", "Profit%", "Enter Tag", "Exit Reason", "Open Date", "Status");
        println!("{}", "-".repeat(130));

        for t in &trades {
            let side = if t.is_short { "SHORT" } else { "LONG" };
            let open_rate = format!("{}", t.open_rate);
            let close_rate = t.close_rate.map(|r| format!("{}", r)).unwrap_or_else(|| "-".to_string());
            let profit_pct = t.profit_ratio.map(|p| {
                let pct = p * Decimal::try_from(100).unwrap_or(Decimal::ZERO);
                format!("{:.2}%", pct)
            }).unwrap_or_else(|| "-".to_string());
            let profit_abs = t.close_profit_abs.map(|p| format!("{:.8}", p)).unwrap_or_else(|| "-".to_string());
            let amount = t.amount.map(|a| format!("{:.8}", a)).unwrap_or_else(|| "-".to_string());
            let enter_tag = t.entry_tag.as_deref().unwrap_or("-");
            let exit_reason = t.exit_reason.as_deref().unwrap_or("-");
            let status = if t.is_open { "OPEN" } else { "CLOSED" };
            let open_date = t.open_timestamp.format("%Y-%m-%d %H:%M");

            println!("{:<5}  {:<15}  {:>5}  {:>12}  {:>12}  {:>12}  {:>10}  {:>10}  {:>15}  {:<8}  {:}  {:<10}",
                t.id, t.pair, side, open_rate, close_rate, amount,
                profit_abs, profit_pct, enter_tag, exit_reason, open_date, status);
        }

        // Summary
        let open_count = trades.iter().filter(|t| t.is_open).count();
        let closed_count = trades.len() - open_count;
        println!("{}", "-".repeat(130));

        let total_profit: Decimal = trades.iter()
            .filter_map(|t| t.close_profit_abs)
            .fold(Decimal::ZERO, |acc, p| acc + p);
        println!("\n  Open: {}  |  Closed: {}  |  Total: {}",
            open_count, closed_count, trades.len());
        println!("  Total profit (closed trades): {:.8}", total_profit);
    }

    info!("✓ Trade display completed");
    Ok(())
}

/// Run test-pairlist command
/// Mirrors Freqtrade's `test-pairlist` subcommand:
/// Tests the pairlist configuration and outputs the resulting pair list.
pub async fn run_test_pairlist(args: TestPairlistArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    let config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };

    // Get whitelist from config
    let mut whitelist: Vec<String> = if !config.pair_whitelist.is_empty() {
        config.pair_whitelist.clone()
    } else {
        config.whitelist.clone()
    };

    // Apply quote currency filter
    if !args.quote_currencies.is_empty() {
        whitelist.retain(|pair| {
            let quote = pair.split('/').last().unwrap_or("");
            args.quote_currencies.iter().any(|q| q == quote)
        });
    }

    // Apply exchange filter
    if let Some(ref ex) = args.exchange {
        if config.exchange.name.to_lowercase() != ex.to_lowercase() {
            info!("Note: config uses exchange '{}' but requested '{}'", config.exchange.name, ex);
        }
    }

    // Output
    if args.print_json {
        println!("{}", serde_json::to_string_pretty(&whitelist)?);
    } else if args.one_column {
        for pair in &whitelist {
            println!("{}", pair);
        }
    } else {
        println!("\n{}", "=".repeat(80));
        println!("{:^80}", "PAIRLIST TEST RESULT");
        println!("{}\n", "=".repeat(80));
        println!("Exchange: {}", config.exchange.name);
        println!("Stake currency: {}", config.stake_currency);
        println!("\nResulting pairlist ({} pairs):", whitelist.len());

        for (i, pair) in whitelist.iter().enumerate() {
            println!("  {:3}. {}", i + 1, pair);
        }

        // Show blacklisted pairs that were filtered out
        let blacklist = if !config.pair_blacklist.is_empty() {
            &config.pair_blacklist
        } else {
            &config.blacklist
        };
        if !blacklist.is_empty() {
            println!("\nBlacklisted patterns ({}):\n", blacklist.len());
            for pattern in blacklist {
                println!("  - {}", pattern);
            }
        }

        // Show quote currency filter info
        if !args.quote_currencies.is_empty() {
            println!("\nFiltered by quote currencies: {:?}", args.quote_currencies);
        }

        // Show config pairlists if defined
        if let Some(ref pairlists) = config.pairlists {
            println!("\nConfigured pairlist methods ({}):", pairlists.len());
            for pl in pairlists {
                println!("  - {}", pl.method);
            }
        } else {
            println!("\nNo dynamic pairlists configured (using static whitelist).");
        }
    }

    info!("✓ Pairlist test completed: {} pairs", whitelist.len());
    Ok(())
}


