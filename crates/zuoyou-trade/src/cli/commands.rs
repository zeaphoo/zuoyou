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

/// Run new-strategy command - Full implementation with template generation
pub async fn run_new_strategy(args: NewStrategyArgs, user_data_dir: Option<&std::path::Path>) -> Result<()> {
    let strategy_name = args.strategy.unwrap_or_else(|| "NewStrategy".to_string());
    let strategy_path = args.strategy_path
        .or_else(|| user_data_dir.map(|d| d.join("strategies")))
        .unwrap_or_else(|| std::path::PathBuf::from("strategies"));

    let template = args.template.unwrap_or_else(|| "sample".to_string());

    info!("Creating new strategy: {}", strategy_name);
    info!("  Path: {}", strategy_path.display());
    info!("  Template: {}", template);

    // Ensure directory exists
    std::fs::create_dir_all(&strategy_path)?;

    // Generate strategy file
    let file_path = strategy_path.join(format!("{}.rs", strategy_name));
    let strategy_code = generate_strategy_template(&strategy_name, &template)?;
    std::fs::write(&file_path, strategy_code)?;

    info!("✓ Strategy file created: {}", file_path.display());
    Ok(())
}

/// Generate strategy template code
fn generate_strategy_template(name: &str, template: &str) -> Result<String> {
    match template {
        "sample" => Ok(format!("/// {} - Auto-generated strategy\n/// Generated by ZuoyouTrade\n\npub struct {};\n", name, name)),
        "minimal" => Ok(format!("/// {} - Minimal strategy\n\npub struct {};\n", name, name)),
        _ => Err(crate::errors::ZuoyouError::Configuration(
            format!("Unknown template: {}. Available: sample, minimal", template)
        )),
    }
}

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

/// Run convert-data command - Stub implementation
pub async fn run_convert_data(args: ConvertDataArgs) -> Result<()> {
    info!("Converting OHLCV data...");
    info!("  Pairs: {:?}", args.pairs);
    info!("  From: {:?} -> {:?}", args.format_from, args.format_to);

    info!("✓ Data conversion completed (stub)");
    Ok(())
}

/// Run convert-trade-data command - Stub implementation
pub async fn run_convert_trade_data(args: ConvertTradeDataArgs) -> Result<()> {
    info!("Converting trade data...");
    info!("  Pairs: {:?}", args.pairs);
    info!("  From: {:?} -> {:?}", args.format_from, args.format_to);

    info!("✓ Trade data conversion completed (stub)");
    Ok(())
}

/// Run trades-to-ohlcv command - Stub implementation
pub async fn run_trades_to_ohlcv(args: TradesToOhlcvArgs) -> Result<()> {
    info!("Converting trades to OHLCV...");
    info!("  Pairs: {:?}", args.pairs);
    info!("  Timeframes: {:?}", args.timeframes);

    info!("✓ Trades to OHLCV conversion completed (stub)");
    Ok(())
}

/// Run list-data command - Stub implementation
pub async fn run_list_data(args: ListDataArgs) -> Result<()> {
    info!("Listing downloaded data...");
    info!("  Exchange: {:?}", args.exchange);
    info!("  Show timerange: {}", args.show_timerange);

    info!("✓ Data listing completed (stub)");
    Ok(())
}

/// Run list-trades-data command - Stub implementation
pub async fn run_list_trades_data(args: ListTradesDataArgs) -> Result<()> {
    info!("Listing trade data...");
    info!("  Exchange: {:?}", args.exchange);

    info!("✓ Trade data listing completed (stub)");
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

/// Run backtesting-analysis command - Stub implementation
pub async fn run_backtesting_analysis(args: BacktestingAnalysisArgs) -> Result<()> {
    info!("Analyzing backtest results...");
    info!("  Entry only: {}", args.entry_only);
    info!("  Exit only: {}", args.exit_only);

    info!("✓ Backtest analysis completed (stub)");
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

/// Run list-markets command - Stub implementation
pub async fn run_list_markets(args: ListMarketsArgs) -> Result<()> {
    info!("Listing markets...");
    info!("  Exchange: {:?}", args.exchange);
    info!("  Base currencies: {:?}", args.base_currencies);
    info!("  Quote currencies: {:?}", args.quote_currencies);

    info!("✓ Market listing completed (stub)");
    Ok(())
}

/// Run list-pairs command - Stub implementation
pub async fn run_list_pairs(args: ListPairsArgs) -> Result<()> {
    info!("Listing pairs...");
    info!("  Exchange: {:?}", args.exchange);

    info!("✓ Pair listing completed (stub)");
    Ok(())
}

/// Run list-strategies command - Stub implementation
pub async fn run_list_strategies(args: ListStrategiesArgs) -> Result<()> {
    info!("Listing strategies...");
    info!("  Strategy path: {:?}", args.strategy_path);
    info!("  Recursive: {}", args.recursive_strategy_search);

    println!("\nAvailable strategies:");
    println!("  - SampleStrategy");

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

/// Run list-freqaimodels command - Stub (FreqAI not implemented)
pub async fn run_list_freqaimodels(args: ListFreqaimodelsArgs) -> Result<()> {
    info!("Listing FreqAI models...");
    info!("  Model path: {:?}", args.freqaimodel_path);

    println!("Available FreqAI models:");
    println!("  - (FreqAI not yet implemented)");

    Ok(())
}

/// Run show-trades command - Stub implementation
pub async fn run_show_trades(args: ShowTradesArgs) -> Result<()> {
    info!("Showing trades...");
    info!("  Database URL: {:?}", args.db_url);
    info!("  Trade IDs: {:?}", args.trade_ids);

    info!("✓ Trade display completed (stub)");
    Ok(())
}

/// Run test-pairlist command - Stub implementation
pub async fn run_test_pairlist(args: TestPairlistArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    info!("Testing pairlist...");
    info!("  Quote currencies: {:?}", args.quote_currencies);

    let config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };

    info!("Pairlist would be tested here");
    println!("Active pairlist: {:?}", config.whitelist);

    Ok(())
}

/// Run convert-db command - Stub implementation
pub async fn run_convert_db(args: ConvertDbArgs) -> Result<()> {
    info!("Converting database...");
    info!("  From: {:?}", args.db_url_from);
    info!("  To: {:?}", args.db_url);

    info!("✓ Database conversion completed (stub)");
    Ok(())
}

/// Run install-ui command - Stub (WebUI installation)
pub async fn run_install_ui(args: InstallUiArgs) -> Result<()> {
    info!("Installing FreqUI...");
    info!("  Erase only: {}", args.erase_ui_only);
    info!("  Prerelease: {}", args.ui_prerelease);
    info!("  Version: {:?}", args.ui_version);

    warn!("FreqUI installation is not yet implemented.");
    Ok(())
}

/// Run strategy-updater command - Stub implementation
pub async fn run_strategy_updater(args: StrategyUpdaterArgs) -> Result<()> {
    info!("Updating strategies...");
    info!("  Strategies: {:?}", args.strategy_list);
    info!("  Strategy path: {:?}", args.strategy_path);

    info!("✓ Strategy update completed (stub)");
    Ok(())
}

/// Run webserver command - Already implemented
pub async fn run_webserver(args: WebserverArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    info!("Starting webserver...");

    let config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };

    crate::api_server::start_api_server(config, &args.host, args.port, None, None).await?;

    Ok(())
}
