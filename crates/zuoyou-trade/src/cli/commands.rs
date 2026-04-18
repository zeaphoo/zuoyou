use crate::cli::*;
use crate::config::{ConfigBuilder, validate_config_consistency};
use crate::errors::Result;
use tracing::{info, error};

/// Run trade command
pub async fn run_trade(args: TradeArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    info!("Starting trade mode...");
    
    let mut config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };
    
    // Apply CLI overrides
    if let Some(strategy) = args.strategy {
        config.strategy = strategy;
    }
    if let Some(strategy_path) = args.strategy_path {
        config.strategy_path = Some(strategy_path.to_string_lossy().to_string());
    }
    if args.recursive_strategy_search {
        config.recursive_strategy_search = true;
    }
    if let Some(db_url) = args.db_url {
        config.db_url = db_url;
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
    
    // Validate config
    validate_config_consistency(&config)?;
    
    info!("Trade configuration:");
    info!("  Strategy: {}", config.strategy);
    info!("  Exchange: {}", config.exchange.name);
    info!("  Dry run: {}", config.dry_run);
    info!("  Dry run wallet: {}", config.dry_run_wallet);
    
    // TODO: Start trading bot
    info!("Trading bot would start here");
    
    Ok(())
}

/// Run create-userdir command
pub async fn run_create_userdir(args: CreateUserdirArgs, user_data_dir: Option<&std::path::Path>) -> Result<()> {
    let dir = user_data_dir.unwrap_or_else(|| std::path::Path::new("user_data"));
    
    info!("Creating user data directory: {}", dir.display());
    
    // Create directory structure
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
        info!("Created: {}", path.display());
    }
    
    if args.reset {
        info!("Reset flag set - would reset sample files");
    }
    
    Ok(())
}

/// Run new-config command
pub async fn run_new_config(_args: NewConfigArgs, output: Option<&std::path::Path>) -> Result<()> {
    let output = output.unwrap_or_else(|| std::path::Path::new("config.json"));
    
    info!("Creating new config file: {}", output.display());
    
    let config = ConfigBuilder::new().build();
    let json = serde_json::to_string_pretty(&config)?;
    std::fs::write(output, json)?;
    
    info!("Config file created successfully");
    
    Ok(())
}

/// Run show-config command
pub async fn run_show_config(args: ShowConfigArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    let config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };
    
    let mut display_config = config.clone();
    
    if !args.show_sensitive {
        // Hide sensitive data
        display_config.exchange.key = Some("***".to_string());
        display_config.exchange.secret = Some("***".to_string());
        display_config.exchange.password = Some("***".to_string());
        
        if let Some(ref mut api) = display_config.api_server {
            api.jwt_secret_key = "***".to_string();
            api.password = "***".to_string();
        }
    }
    
    println!("{}", serde_json::to_string_pretty(&display_config)?);
    
    Ok(())
}

/// Run new-strategy command
pub async fn run_new_strategy(args: NewStrategyArgs, user_data_dir: Option<&std::path::Path>) -> Result<()> {
    let strategy_name = args.strategy.unwrap_or_else(|| "NewStrategy".to_string());
    let strategy_path = args.strategy_path
        .or_else(|| user_data_dir.map(|d| d.join("strategies")))
        .unwrap_or_else(|| std::path::PathBuf::from("strategies"));
    
    let template = args.template.unwrap_or_else(|| "sample".to_string());
    
    info!("Creating new strategy: {}", strategy_name);
    info!("  Path: {}", strategy_path.display());
    info!("  Template: {}", template);
    
    // TODO: Generate strategy file from template
    info!("Strategy creation would happen here");
    
    Ok(())
}

/// Run download-data command
pub async fn run_download_data(args: DownloadDataArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    info!("Downloading data...");
    
    let mut config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };
    
    // Apply CLI overrides
    if let Some(exchange) = args.exchange {
        config.exchange.name = exchange;
    }
    
    // Validate days and timerange are not both specified
    if args.days.is_some() && args.timerange.is_some() {
        return Err(crate::errors::ZuoyouError::Configuration(
            "--days and --timerange are mutually exclusive. You can only specify one or the other.".to_string()
        ));
    }
    
    let pairs = if !args.pairs.is_empty() {
        args.pairs
    } else {
        config.whitelist.clone()
    };
    
    if pairs.is_empty() {
        return Err(crate::errors::ZuoyouError::Configuration(
            "Downloading data requires a list of pairs. Please check the documentation on how to configure this.".to_string()
        ));
    }
    
    let timeframes = if !args.timeframes.is_empty() {
        args.timeframes
    } else {
        vec![config.timeframe.clone()]
    };
    
    // Convert days to timerange if specified
    let timerange = if let Some(days) = args.days {
        let since_date = chrono::Utc::now() - chrono::Duration::days(days as i64);
        let since_str = since_date.format("%Y%m%d").to_string();
        Some(format!("{}-", since_str))
    } else {
        args.timerange.clone()
    };
    
    info!("Download configuration:");
    info!("  Exchange: {}", config.exchange.name);
    info!("  Pairs: {:?}", pairs);
    info!("  Timeframes: {:?}", timeframes);
    info!("  Timerange: {:?}", timerange);
    info!("  Days: {:?}", args.days);
    info!("  Prepend data: {}", args.prepend_data);
    info!("  Erase: {}", args.erase);
    
    // Create download config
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
        max_concurrent_downloads: if args.no_parallel_download {
            Some(1)
        } else {
            Some(5) // Default concurrency
        },
        prepend: args.prepend_data,
    };
    
    // Execute download
    let downloader = crate::data::downloader::DataDownloader::new(config)?;
    downloader.download_data(&download_config).await?;
    
    info!("Data download completed successfully!");
    Ok(())
}

/// Run convert-data command
pub async fn run_convert_data(args: ConvertDataArgs) -> Result<()> {
    info!("Converting OHLCV data...");
    info!("  Pairs: {:?}", args.pairs);
    info!("  From: {:?}", args.format_from);
    info!("  To: {:?}", args.format_to);
    
    // TODO: Implement data conversion
    info!("Data conversion would happen here");
    
    Ok(())
}

/// Run convert-trade-data command
pub async fn run_convert_trade_data(args: ConvertTradeDataArgs) -> Result<()> {
    info!("Converting trade data...");
    info!("  Pairs: {:?}", args.pairs);
    info!("  From: {:?}", args.format_from);
    info!("  To: {:?}", args.format_to);
    
    // TODO: Implement trade data conversion
    info!("Trade data conversion would happen here");
    
    Ok(())
}

/// Run trades-to-ohlcv command
pub async fn run_trades_to_ohlcv(args: TradesToOhlcvArgs) -> Result<()> {
    info!("Converting trades to OHLCV...");
    info!("  Pairs: {:?}", args.pairs);
    info!("  Timeframes: {:?}", args.timeframes);
    
    // TODO: Implement trades to OHLCV conversion
    info!("Trades to OHLCV conversion would happen here");
    
    Ok(())
}

/// Run list-data command
pub async fn run_list_data(args: ListDataArgs) -> Result<()> {
    info!("Listing downloaded data...");
    info!("  Exchange: {:?}", args.exchange);
    info!("  Show timerange: {}", args.show_timerange);
    
    // TODO: Implement data listing
    info!("Data listing would happen here");
    
    Ok(())
}

/// Run list-trades-data command
pub async fn run_list_trades_data(args: ListTradesDataArgs) -> Result<()> {
    info!("Listing trade data...");
    info!("  Exchange: {:?}", args.exchange);
    
    // TODO: Implement trades data listing
    info!("Trades data listing would happen here");
    
    Ok(())
}

/// Run backtesting command
pub async fn run_backtesting(args: BacktestingArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    info!("Running backtest...");
    
    let mut config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };
    
    // Apply CLI overrides
    if let Some(strategy) = args.strategy {
        config.strategy = strategy;
    }
    if let Some(timeframe) = args.timeframe {
        config.timeframe = timeframe;
    }
    if let Some(ref timerange) = args.timerange {
        info!("Timerange: {}", timerange);
    }
    if let Some(max_open_trades) = args.max_open_trades {
        config.max_open_trades = max_open_trades;
    }
    if let Some(stake_amount) = args.stake_amount {
        config.stake_amount = stake_amount;
    }
    if let Some(fee) = args.fee {
        config.fee = Some(fee);
    }
    
    info!("Backtest configuration:");
    info!("  Strategy: {}", config.strategy);
    info!("  Timeframe: {}", config.timeframe);
    info!("  Max open trades: {}", config.max_open_trades);
    info!("  Position stacking: {}", args.enable_position_stacking);
    info!("  Enable protections: {}", args.enable_protections);
    
    // Create backtest config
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
        export_filename: args.export,
    };
    
    // Run backtest
    info!("Running backtest...");
    // Load strategy
    let strategy = crate::strategy::StrategyResolver::load_strategy(&config.strategy)?;
    let backtest = crate::optimize::backtest::BacktestEngine::new(config, strategy);
    let results = backtest.run(&backtest_config).await?;
    
    // Display results
    info!("\n{}", crate::optimize::backtest::format_backtest_results(&results));
    
    Ok(())
}

/// Run backtesting-show command
pub async fn run_backtesting_show(args: BacktestingShowArgs) -> Result<()> {
    info!("Showing backtest results...");
    info!("  Export directory: {:?}", args.export_directory);
    info!("  Show pair list: {}", args.show_pair_list);
    
    // TODO: Show backtest results
    info!("Backtest results would be shown here");
    
    Ok(())
}

/// Run backtesting-analysis command
pub async fn run_backtesting_analysis(args: BacktestingAnalysisArgs) -> Result<()> {
    info!("Analyzing backtest results...");
    info!("  Entry only: {}", args.entry_only);
    info!("  Exit only: {}", args.exit_only);
    
    // TODO: Analyze backtest results
    info!("Backtest analysis would happen here");
    
    Ok(())
}

/// Run edge command (deprecated)
pub async fn run_edge(_args: EdgeArgs) -> Result<()> {
    error!("Edge is no longer supported and has been removed from Freqtrade with 2025.6.");
    Err(crate::errors::ZuoyouError::Configuration(
        "Edge is no longer supported".to_string()
    ))
}

/// Run hyperopt command
pub async fn run_hyperopt(args: HyperoptArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    info!("Running hyperopt...");
    
    let mut config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };
    
    // Apply CLI overrides
    if let Some(strategy) = args.strategy {
        config.strategy = strategy;
    }
    
    info!("Hyperopt configuration:");
    info!("  Strategy: {}", config.strategy);
    info!("  Epochs: {:?}", args.epochs);
    info!("  Spaces: {:?}", args.spaces);
    
    // Create hyperopt config
    let epochs = args.epochs.unwrap_or(100);
    let spaces = if args.spaces.is_empty() {
        "all".to_string()
    } else {
        args.spaces.join(",")
    };
    
    info!("Running hyperopt with {} epochs, spaces: {}...", epochs, spaces);
    // Load strategy
    let strategy = crate::strategy::StrategyResolver::load_strategy(&config.strategy)?;
    // Build parameter space from spaces string
    let param_space = crate::optimize::hyperopt::ParameterSpace::new();
    let mut hyperopt = crate::optimize::hyperopt::HyperoptEngine::new(
        config.clone(),
        strategy,
        param_space,
    );
    
    // Run hyperopt
    let results = hyperopt.run(epochs as usize).await?;
    
    // Display results
    if let Some(best) = results.first() {
        info!("\nBest hyperopt result:");
        info!("  Loss: {:.6}", best.loss);
        info!("  Total profit: {:.2}", best.total_profit);
        info!("  Trade count: {}", best.total_trades);
        info!("  Win rate: {:.2}%", best.win_rate * 100.0);
    }
    
    info!("\nHyperopt completed successfully!");
    Ok(())
}

/// Run hyperopt-list command
pub async fn run_hyperopt_list(args: HyperoptListArgs) -> Result<()> {
    info!("Listing hyperopt results...");
    info!("  Best only: {}", args.best);
    info!("  Profitable only: {}", args.profitable);
    
    // TODO: List hyperopt results
    info!("Hyperopt results would be listed here");
    
    Ok(())
}

/// Run hyperopt-show command
pub async fn run_hyperopt_show(args: HyperoptShowArgs) -> Result<()> {
    info!("Showing hyperopt results...");
    info!("  Show index: {:?}", args.show_index);
    
    // TODO: Show hyperopt results
    info!("Hyperopt results would be shown here");
    
    Ok(())
}

/// Run lookahead-analysis command
pub async fn run_lookahead_analysis(args: LookaheadAnalysisArgs) -> Result<()> {
    info!("Running lookahead analysis...");
    info!("  Minimum trade amount: {:?}", args.minimum_trade_amount);
    info!("  Targeted trade amount: {:?}", args.targeted_trade_amount);
    
    // TODO: Run lookahead analysis
    info!("Lookahead analysis would run here");
    
    Ok(())
}

/// Run recursive-analysis command
pub async fn run_recursive_analysis(args: RecursiveAnalysisArgs) -> Result<()> {
    info!("Running recursive analysis...");
    info!("  Startup candle: {:?}", args.startup_candle);
    
    // TODO: Run recursive analysis
    info!("Recursive analysis would run here");
    
    Ok(())
}

/// Run list-exchanges command
pub async fn run_list_exchanges(args: ListExchangesArgs) -> Result<()> {
    use crate::constants::SUPPORTED_EXCHANGES;
    
    info!("Listing exchanges...");
    
    if args.all {
        println!("All CCXT exchanges (not all are supported):");
        // TODO: List all CCXT exchanges
    } else {
        println!("Supported exchanges:");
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
pub async fn run_list_markets(args: ListMarketsArgs) -> Result<()> {
    info!("Listing markets...");
    info!("  Exchange: {:?}", args.exchange);
    info!("  Base currencies: {:?}", args.base_currencies);
    info!("  Quote currencies: {:?}", args.quote_currencies);
    
    // TODO: List markets
    info!("Markets would be listed here");
    
    Ok(())
}

/// Run list-pairs command
pub async fn run_list_pairs(args: ListPairsArgs) -> Result<()> {
    info!("Listing pairs...");
    info!("  Exchange: {:?}", args.exchange);
    
    // TODO: List pairs
    info!("Pairs would be listed here");
    
    Ok(())
}

/// Run list-strategies command
pub async fn run_list_strategies(args: ListStrategiesArgs) -> Result<()> {
    info!("Listing strategies...");
    info!("  Strategy path: {:?}", args.strategy_path);
    info!("  Recursive: {}", args.recursive_strategy_search);
    
    // TODO: List strategies
    println!("Available strategies:");
    println!("  - SampleStrategy");
    
    Ok(())
}

/// Run list-timeframes command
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

/// Run list-hyperopt-loss command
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

/// Run list-freqaimodels command
pub async fn run_list_freqaimodels(args: ListFreqaimodelsArgs) -> Result<()> {
    info!("Listing FreqAI models...");
    info!("  Model path: {:?}", args.freqaimodel_path);
    
    // TODO: List FreqAI models
    println!("Available FreqAI models:");
    println!("  - (FreqAI not yet implemented)");
    
    Ok(())
}

/// Run show-trades command
pub async fn run_show_trades(args: ShowTradesArgs) -> Result<()> {
    info!("Showing trades...");
    info!("  Database URL: {:?}", args.db_url);
    info!("  Trade IDs: {:?}", args.trade_ids);
    
    // TODO: Show trades
    info!("Trades would be shown here");
    
    Ok(())
}

/// Run test-pairlist command
pub async fn run_test_pairlist(args: TestPairlistArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    info!("Testing pairlist...");
    info!("  Quote currencies: {:?}", args.quote_currencies);
    
    let config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };
    
    // TODO: Test pairlist
    info!("Pairlist would be tested here");
    println!("Active pairlist: {:?}", config.whitelist);
    
    Ok(())
}

/// Run convert-db command
pub async fn run_convert_db(args: ConvertDbArgs) -> Result<()> {
    info!("Converting database...");
    info!("  From: {:?}", args.db_url_from);
    info!("  To: {:?}", args.db_url);
    
    // TODO: Convert database
    info!("Database conversion would happen here");
    
    Ok(())
}

/// Run install-ui command
pub async fn run_install_ui(args: InstallUiArgs) -> Result<()> {
    info!("Installing FreqUI...");
    info!("  Erase only: {}", args.erase_ui_only);
    info!("  Prerelease: {}", args.ui_prerelease);
    info!("  Version: {:?}", args.ui_version);
    
    // TODO: Install FreqUI
    info!("FreqUI installation would happen here");
    
    Ok(())
}

/// Run strategy-updater command
pub async fn run_strategy_updater(args: StrategyUpdaterArgs) -> Result<()> {
    info!("Updating strategies...");
    info!("  Strategies: {:?}", args.strategy_list);
    info!("  Strategy path: {:?}", args.strategy_path);
    
    // TODO: Update strategies
    info!("Strategy update would happen here");
    
    Ok(())
}

/// Run webserver command
pub async fn run_webserver(args: WebserverArgs, config_path: Option<&std::path::Path>) -> Result<()> {
    info!("Starting webserver...");
    
    let config = if let Some(path) = config_path {
        ConfigBuilder::from_file(path)?.build()
    } else {
        ConfigBuilder::new().build()
    };
    
    info!("Webserver configuration:");
    info!("  Host: {}", args.host);
    info!("  Port: {}", args.port);
    
    // Start API server
    crate::api_server::start_api_server(config, &args.host, args.port, None, None).await?;
    
    Ok(())
}
