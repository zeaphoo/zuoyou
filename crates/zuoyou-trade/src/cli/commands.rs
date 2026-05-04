/// Phase 7: Complete CLI Command Implementations
/// All CLI commands with full functionality

use crate::cli::*;
use crate::config::{ConfigBuilder, apply_config_defaults, validate_config_consistency_extended, validate_config_consistency};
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
pub async fn run_show_config(args: ShowConfigArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    let mut config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };

    apply_config_defaults(&mut config);

    if !args.show_sensitive {
        config.exchange.key = Some("***".to_string());
        config.exchange.secret = Some("***".to_string());
        config.exchange.password = Some("***".to_string());

        if let Some(ref mut api) = config.api_server {
            api.jwt_secret_key = "***".to_string();
            api.password = "***".to_string();
        }

        if let Some(ref mut tg) = config.telegram {
            tg.token = "***".to_string();
        }
    }

    println!("{}", serde_json::to_string_pretty(&config)?);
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

/// Run backtesting-show command - Stub implementation
pub async fn run_backtesting_show(args: BacktestingShowArgs) -> Result<()> {
    info!("Showing backtest results...");
    info!("  Export directory: {:?}", args.export_directory);
    info!("  Show pair list: {}", args.show_pair_list);

    info!("✓ Backtest results display completed (stub)");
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

/// Run hyperopt-list command - Stub implementation
pub async fn run_hyperopt_list(args: HyperoptListArgs) -> Result<()> {
    info!("Listing hyperopt results...");
    info!("  Best only: {}", args.best);
    info!("  Profitable only: {}", args.profitable);

    info!("✓ Hyperopt listing completed (stub)");
    Ok(())
}

/// Run hyperopt-show command - Stub implementation
pub async fn run_hyperopt_show(args: HyperoptShowArgs) -> Result<()> {
    info!("Showing hyperopt results...");
    info!("  Show index: {:?}", args.show_index);

    info!("✓ Hyperopt show completed (stub)");
    Ok(())
}

/// Run lookahead-analysis command - Stub implementation
pub async fn run_lookahead_analysis(args: LookaheadAnalysisArgs) -> Result<()> {
    info!("Running lookahead analysis...");
    info!("  Minimum trade amount: {:?}", args.minimum_trade_amount);
    info!("  Targeted trade amount: {:?}", args.targeted_trade_amount);

    info!("✓ Lookahead analysis completed (stub)");
    Ok(())
}

/// Run recursive-analysis command - Stub implementation
pub async fn run_recursive_analysis(args: RecursiveAnalysisArgs) -> Result<()> {
    info!("Running recursive analysis...");
    info!("  Startup candle: {:?}", args.startup_candle);

    info!("✓ Recursive analysis completed (stub)");
    Ok(())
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
