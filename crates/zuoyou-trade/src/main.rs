use clap::Parser;
use zuoyou_trade::cli::{Cli, Commands};
use zuoyou_trade::cli::commands::*;
use zuoyou_trade::errors::Result;
use tracing::info;

#[tokio::main]
async fn main() -> Result<()> {
    // Parse CLI first to get verbose level
    let cli = Cli::parse();

    // Initialize logging
    let log_level = match std::env::var("RUST_LOG") {
        Ok(level) => level,
        Err(_) => {
            match cli.verbose {
                0 => "info",
                1 => "debug",
                _ => "trace",
            }.to_string()
        }
    };

    tracing_subscriber::fmt()
        .with_env_filter(log_level)
        .init();

    info!("Zuoyou Trade v{} starting...", zuoyou_trade::constants::VERSION);

    // Get config paths from CLI (all --config options)
    let config_paths: Vec<&std::path::Path> = cli.config.iter().map(|p| p.as_path()).collect();
    let config_path = config_paths.first().copied();
    let userdir = cli.userdir.as_deref();

    match cli.command {
        Commands::Trade(args) => {
            run_trade(args, config_path).await?;
        }
        Commands::CreateUserdir(args) => {
            run_create_userdir(args, userdir).await?;
        }
        Commands::NewConfig(args) => {
            run_new_config(args, userdir).await?;
        }
        Commands::ShowConfig(args) => {
            run_show_config(args, &config_paths).await?;
        }
        Commands::NewStrategy(args) => {
            run_new_strategy(args, userdir).await?;
        }
        Commands::DownloadData(args) => {
            run_download_data(args, config_path).await?;
        }
        Commands::ConvertData(args) => {
            run_convert_data(args).await?;
        }
        Commands::ConvertTradeData(args) => {
            run_convert_trade_data(args).await?;
        }
        Commands::TradesToOhlcv(args) => {
            run_trades_to_ohlcv(args).await?;
        }
        Commands::ListData(args) => {
            run_list_data(args).await?;
        }
        Commands::ListTradesData(args) => {
            run_list_trades_data(args).await?;
        }
        Commands::Backtesting(args) => {
            run_backtesting(args, config_path).await?;
        }
        Commands::BacktestingShow(args) => {
            run_backtesting_show(args).await?;
        }
        Commands::BacktestingAnalysis(args) => {
            run_backtesting_analysis(args).await?;
        }
        Commands::Edge(args) => {
            run_edge(args).await?;
        }
        Commands::Hyperopt(args) => {
            run_hyperopt(args, config_path).await?;
        }
        Commands::HyperoptList(args) => {
            run_hyperopt_list(args).await?;
        }
        Commands::HyperoptShow(args) => {
            run_hyperopt_show(args).await?;
        }
        Commands::LookaheadAnalysis(args) => {
            run_lookahead_analysis(args, config_path).await?;
        }
        Commands::RecursiveAnalysis(args) => {
            run_recursive_analysis(args, config_path).await?;
        }
        Commands::ListExchanges(args) => {
            run_list_exchanges(args).await?;
        }
        Commands::ListMarkets(args) => {
            run_list_markets(args).await?;
        }
        Commands::ListPairs(args) => {
            run_list_pairs(args).await?;
        }
        Commands::ListStrategies(args) => {
            run_list_strategies(args).await?;
        }
        Commands::ListTimeframes(args) => {
            run_list_timeframes(args).await?;
        }
        Commands::ListHyperoptLoss(args) => {
            run_list_hyperopt_loss(args).await?;
        }
        Commands::ListFreqaimodels(args) => {
            run_list_freqaimodels(args).await?;
        }
        Commands::ShowTrades(args) => {
            run_show_trades(args).await?;
        }
        Commands::TestPairlist(args) => {
            run_test_pairlist(args, config_path).await?;
        }
        Commands::ConvertDb(args) => {
            run_convert_db(args).await?;
        }
        Commands::InstallUi(args) => {
            run_install_ui(args).await?;
        }
        Commands::StrategyUpdater(args) => {
            run_strategy_updater(args).await?;
        }
        Commands::Webserver(args) => {
            run_webserver(args, config_path).await?;
        }
    }

    Ok(())
}
