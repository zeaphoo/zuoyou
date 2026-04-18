/// CLI module for zuoyou-trade
/// 
/// This module provides command-line interface functionality
/// compatible with freqtrade's CLI.

pub mod commands;
pub mod options;

use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// Main CLI structure
#[derive(Parser, Debug)]
#[command(name = "zuoyou-trade")]
#[command(about = "Zuoyou Trade - A Rust quantitative trading bot compatible with Freqtrade")]
#[command(version)]
pub struct Cli {
    /// Configuration file(s)
    #[arg(short, long, value_name = "PATH")]
    pub config: Vec<PathBuf>,

    /// User data directory
    #[arg(long, value_name = "PATH")]
    pub userdir: Option<PathBuf>,

    /// Data directory
    #[arg(short, long, value_name = "PATH")]
    pub datadir: Option<PathBuf>,

    /// Verbose mode (-vv for more, -vvv to get all messages)
    #[arg(short, long, action = clap::ArgAction::Count)]
    pub verbose: u8,

    /// Log to file
    #[arg(long, value_name = "FILE")]
    pub logfile: Option<String>,

    /// Subcommand
    #[command(subcommand)]
    pub command: Commands,
}

/// Available subcommands
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Trade module - run the trading bot
    Trade(TradeArgs),

    /// Create user-data directory
    CreateUserdir(CreateUserdirArgs),

    /// Create new config
    NewConfig(NewConfigArgs),

    /// Show resolved config
    ShowConfig(ShowConfigArgs),

    /// Create new strategy
    NewStrategy(NewStrategyArgs),

    /// Download backtesting data
    DownloadData(DownloadDataArgs),

    /// Convert candle (OHLCV) data from one format to another
    ConvertData(ConvertDataArgs),

    /// Convert trade data from one format to another
    ConvertTradeData(ConvertTradeDataArgs),

    /// Convert trade data to OHLCV data
    TradesToOhlcv(TradesToOhlcvArgs),

    /// List downloaded data
    ListData(ListDataArgs),

    /// List trade data
    ListTradesData(ListTradesDataArgs),

    /// Backtesting module
    Backtesting(BacktestingArgs),

    /// Show past Backtest results
    BacktestingShow(BacktestingShowArgs),

    /// Backtest Analysis module
    BacktestingAnalysis(BacktestingAnalysisArgs),

    /// Edge module (deprecated)
    Edge(EdgeArgs),

    /// Hyperopt module
    Hyperopt(HyperoptArgs),

    /// List Hyperopt results
    HyperoptList(HyperoptListArgs),

    /// Show details of Hyperopt results
    HyperoptShow(HyperoptShowArgs),

    /// Check for potential look ahead bias
    LookaheadAnalysis(LookaheadAnalysisArgs),

    /// Check for potential recursive formula issue
    RecursiveAnalysis(RecursiveAnalysisArgs),

    /// Print available exchanges
    ListExchanges(ListExchangesArgs),

    /// Print markets on exchange
    ListMarkets(ListMarketsArgs),

    /// Print pairs on exchange
    ListPairs(ListPairsArgs),

    /// Print available strategies
    ListStrategies(ListStrategiesArgs),

    /// Print available timeframes for the exchange
    ListTimeframes(ListTimeframesArgs),

    /// Print available hyperopt loss functions
    ListHyperoptLoss(ListHyperoptLossArgs),

    /// Print available freqAI models
    ListFreqaimodels(ListFreqaimodelsArgs),

    /// Show trades
    ShowTrades(ShowTradesArgs),

    /// Test your pairlist configuration
    TestPairlist(TestPairlistArgs),

    /// Migrate database to different system
    ConvertDb(ConvertDbArgs),

    /// Install FreqUI
    InstallUi(InstallUiArgs),

    /// Updates outdated strategy files to the current version
    StrategyUpdater(StrategyUpdaterArgs),

    /// Webserver module
    Webserver(WebserverArgs),
}

// Trade command arguments
#[derive(Parser, Debug)]
pub struct TradeArgs {
    /// Override trades database URL
    #[arg(long, value_name = "PATH")]
    pub db_url: Option<String>,

    /// Notify systemd service manager
    #[arg(long)]
    pub sd_notify: bool,

    /// Enforce dry-run for trading
    #[arg(long)]
    pub dry_run: bool,

    /// Starting balance for dry-run
    #[arg(long, value_name = "FLOAT")]
    pub dry_run_wallet: Option<f64>,

    /// Specify fee ratio
    #[arg(long, value_name = "FLOAT")]
    pub fee: Option<f64>,

    /// Specify strategy class name
    #[arg(short, long, value_name = "NAME")]
    pub strategy: Option<String>,

    /// Specify additional strategy lookup path
    #[arg(long, value_name = "PATH")]
    pub strategy_path: Option<PathBuf>,

    /// Recursively search for a strategy
    #[arg(long)]
    pub recursive_strategy_search: bool,
}

// Create-userdir command arguments
#[derive(Parser, Debug)]
pub struct CreateUserdirArgs {
    /// Reset sample files to their original state
    #[arg(long)]
    pub reset: bool,
}

// New-config command arguments
#[derive(Parser, Debug)]
pub struct NewConfigArgs {
    /// Configuration file
    #[arg(short, long, value_name = "PATH")]
    pub config: Option<PathBuf>,
}

// Show-config command arguments
#[derive(Parser, Debug)]
pub struct ShowConfigArgs {
    /// Show sensitive data
    #[arg(long)]
    pub show_sensitive: bool,
}

// New-strategy command arguments
#[derive(Parser, Debug)]
pub struct NewStrategyArgs {
    /// Strategy class name
    #[arg(short, long, value_name = "NAME")]
    pub strategy: Option<String>,

    /// Specify additional strategy lookup path
    #[arg(long, value_name = "PATH")]
    pub strategy_path: Option<PathBuf>,

    /// Template to use
    #[arg(short, long, value_name = "NAME")]
    pub template: Option<String>,
}

// Download-data command arguments
#[derive(Parser, Debug)]
pub struct DownloadDataArgs {
    /// Pairs to download
    #[arg(short, long, value_name = "PAIR")]
    pub pairs: Vec<String>,

    /// File with pairs to download
    #[arg(long, value_name = "PATH")]
    pub pairs_file: Option<PathBuf>,

    /// Days to download
    #[arg(long, value_name = "INT")]
    pub days: Option<i32>,

    /// New pairs days
    #[arg(long, value_name = "INT")]
    pub new_pairs_days: Option<i32>,

    /// Include inactive pairs
    #[arg(long)]
    pub include_inactive: bool,

    /// Disable parallel download
    #[arg(long)]
    pub no_parallel_download: bool,

    /// Specify what timerange of data to use
    #[arg(long, value_name = "TIMERANGE")]
    pub timerange: Option<String>,

    /// Download trades instead of OHLCV data
    #[arg(long)]
    pub download_trades: bool,

    /// Convert trades to OHLCV after download
    #[arg(long)]
    pub convert_trades: bool,

    /// Exchange name
    #[arg(long, value_name = "NAME")]
    pub exchange: Option<String>,

    /// Timeframes to download
    #[arg(short, long, value_name = "TIMEFRAME")]
    pub timeframes: Vec<String>,

    /// Erase existing data
    #[arg(long)]
    pub erase: bool,

    /// Trading mode
    #[arg(long, value_name = "MODE")]
    pub trading_mode: Option<String>,

    /// Candle types
    #[arg(long, value_name = "TYPE")]
    pub candle_types: Vec<String>,

    /// Prepend data
    #[arg(long)]
    pub prepend_data: bool,
}

// Convert-data command arguments
#[derive(Parser, Debug)]
pub struct ConvertDataArgs {
    /// Pairs to convert
    #[arg(short, long, value_name = "PAIR")]
    pub pairs: Vec<String>,

    /// Format from
    #[arg(long, value_name = "FORMAT")]
    pub format_from: Option<String>,

    /// Format to
    #[arg(long, value_name = "FORMAT")]
    pub format_to: Option<String>,

    /// Erase existing data
    #[arg(long)]
    pub erase: bool,

    /// Exchange name
    #[arg(long, value_name = "NAME")]
    pub exchange: Option<String>,

    /// Timeframes
    #[arg(short, long, value_name = "TIMEFRAME")]
    pub timeframes: Vec<String>,

    /// Trading mode
    #[arg(long, value_name = "MODE")]
    pub trading_mode: Option<String>,

    /// Candle types
    #[arg(long, value_name = "TYPE")]
    pub candle_types: Vec<String>,
}

// Convert-trade-data command arguments
#[derive(Parser, Debug)]
pub struct ConvertTradeDataArgs {
    /// Pairs to convert
    #[arg(short, long, value_name = "PAIR")]
    pub pairs: Vec<String>,

    /// Format from
    #[arg(long, value_name = "FORMAT")]
    pub format_from: Option<String>,

    /// Format to
    #[arg(long, value_name = "FORMAT")]
    pub format_to: Option<String>,

    /// Erase existing data
    #[arg(long)]
    pub erase: bool,

    /// Exchange name
    #[arg(long, value_name = "NAME")]
    pub exchange: Option<String>,
}

// Trades-to-ohlcv command arguments
#[derive(Parser, Debug)]
pub struct TradesToOhlcvArgs {
    /// Pairs to convert
    #[arg(short, long, value_name = "PAIR")]
    pub pairs: Vec<String>,

    /// Timeframes
    #[arg(short, long, value_name = "TIMEFRAME")]
    pub timeframes: Vec<String>,

    /// Exchange name
    #[arg(long, value_name = "NAME")]
    pub exchange: Option<String>,

    /// Data format OHLCV
    #[arg(long, value_name = "FORMAT")]
    pub dataformat_ohlcv: Option<String>,

    /// Data format trades
    #[arg(long, value_name = "FORMAT")]
    pub dataformat_trades: Option<String>,

    /// Trading mode
    #[arg(long, value_name = "MODE")]
    pub trading_mode: Option<String>,
}

// List-data command arguments
#[derive(Parser, Debug)]
pub struct ListDataArgs {
    /// Exchange name
    #[arg(long, value_name = "NAME")]
    pub exchange: Option<String>,

    /// Data format OHLCV
    #[arg(long, value_name = "FORMAT")]
    pub dataformat_ohlcv: Option<String>,

    /// Data format trades
    #[arg(long, value_name = "FORMAT")]
    pub dataformat_trades: Option<String>,

    /// Show trades data
    #[arg(long)]
    pub trades: bool,

    /// Pairs to list
    #[arg(short, long, value_name = "PAIR")]
    pub pairs: Vec<String>,

    /// Trading mode
    #[arg(long, value_name = "MODE")]
    pub trading_mode: Option<String>,

    /// Show timerange
    #[arg(long)]
    pub show_timerange: bool,
}

// List-trades-data command arguments
#[derive(Parser, Debug)]
pub struct ListTradesDataArgs {
    /// Exchange name
    #[arg(long, value_name = "NAME")]
    pub exchange: Option<String>,

    /// Data format trades
    #[arg(long, value_name = "FORMAT")]
    pub dataformat_trades: Option<String>,

    /// Pairs to list
    #[arg(short, long, value_name = "PAIR")]
    pub pairs: Vec<String>,

    /// Trading mode
    #[arg(long, value_name = "MODE")]
    pub trading_mode: Option<String>,
}

// Backtesting command arguments
#[derive(Parser, Debug)]
pub struct BacktestingArgs {
    /// Specify timeframe
    #[arg(short, long, value_name = "TIMEFRAME")]
    pub timeframe: Option<String>,

    /// Specify what timerange of data to use
    #[arg(long, value_name = "TIMERANGE")]
    pub timerange: Option<String>,

    /// Data format OHLCV
    #[arg(long, value_name = "FORMAT")]
    pub dataformat_ohlcv: Option<String>,

    /// Max open trades
    #[arg(long, value_name = "INT")]
    pub max_open_trades: Option<i32>,

    /// Stake amount
    #[arg(long, value_name = "AMOUNT")]
    pub stake_amount: Option<String>,

    /// Fee ratio
    #[arg(long, value_name = "FLOAT")]
    pub fee: Option<f64>,

    /// Pairs
    #[arg(short, long, value_name = "PAIR")]
    pub pairs: Vec<String>,

    /// Enable position stacking
    #[arg(long, alias = "eps")]
    pub enable_position_stacking: bool,

    /// Enable protections
    #[arg(long)]
    pub enable_protections: bool,

    /// Enable dynamic pairlist
    #[arg(long)]
    pub enable_dynamic_pairlist: bool,

    /// Dry run wallet
    #[arg(long, value_name = "FLOAT")]
    pub dry_run_wallet: Option<f64>,

    /// Timeframe detail
    #[arg(long, value_name = "TIMEFRAME")]
    pub timeframe_detail: Option<String>,

    /// Strategy list
    #[arg(long, value_name = "NAME")]
    pub strategy_list: Vec<String>,

    /// Export results
    #[arg(long, value_name = "TYPE")]
    pub export: Option<String>,

    /// Export filename
    #[arg(long, value_name = "PATH")]
    pub export_filename: Option<PathBuf>,

    /// Export directory
    #[arg(long, value_name = "PATH")]
    pub export_directory: Option<PathBuf>,

    /// Breakdown
    #[arg(long, value_name = "UNIT")]
    pub breakdown: Vec<String>,

    /// Cache
    #[arg(long, value_name = "AGE")]
    pub cache: Option<String>,

    /// Backtest notes
    #[arg(long, value_name = "TEXT")]
    pub notes: Option<String>,

    /// Strategy
    #[arg(short, long, value_name = "NAME")]
    pub strategy: Option<String>,

    /// Strategy path
    #[arg(long, value_name = "PATH")]
    pub strategy_path: Option<PathBuf>,
}

// Backtesting-show command arguments
#[derive(Parser, Debug)]
pub struct BacktestingShowArgs {
    /// Export filename
    #[arg(long, value_name = "PATH")]
    pub export_filename: Option<PathBuf>,

    /// Export directory
    #[arg(long, value_name = "PATH")]
    pub export_directory: Option<PathBuf>,

    /// Show pair list
    #[arg(long)]
    pub show_pair_list: bool,

    /// Breakdown
    #[arg(long, value_name = "UNIT")]
    pub breakdown: Vec<String>,
}

// Backtesting-analysis command arguments
#[derive(Parser, Debug)]
pub struct BacktestingAnalysisArgs {
    /// Export filename
    #[arg(long, value_name = "PATH")]
    pub export_filename: Option<PathBuf>,

    /// Export directory
    #[arg(long, value_name = "PATH")]
    pub export_directory: Option<PathBuf>,

    /// Analysis groups
    #[arg(long, value_name = "GROUP")]
    pub analysis_groups: Vec<String>,

    /// Enter reason list
    #[arg(long, value_name = "REASON")]
    pub enter_reason_list: Vec<String>,

    /// Exit reason list
    #[arg(long, value_name = "REASON")]
    pub exit_reason_list: Vec<String>,

    /// Indicator list
    #[arg(long, value_name = "INDICATOR")]
    pub indicator_list: Vec<String>,

    /// Entry only
    #[arg(long)]
    pub entry_only: bool,

    /// Exit only
    #[arg(long)]
    pub exit_only: bool,

    /// Timerange
    #[arg(long, value_name = "TIMERANGE")]
    pub timerange: Option<String>,

    /// Analysis rejected
    #[arg(long)]
    pub analysis_rejected: bool,

    /// Analysis to CSV
    #[arg(long)]
    pub analysis_to_csv: bool,

    /// Analysis CSV path
    #[arg(long, value_name = "PATH")]
    pub analysis_csv_path: Option<PathBuf>,
}

// Edge command arguments (deprecated)
#[derive(Parser, Debug)]
pub struct EdgeArgs {
    /// Timeframe
    #[arg(short, long, value_name = "TIMEFRAME")]
    pub timeframe: Option<String>,

    /// Timerange
    #[arg(long, value_name = "TIMERANGE")]
    pub timerange: Option<String>,

    /// Max open trades
    #[arg(long, value_name = "INT")]
    pub max_open_trades: Option<i32>,

    /// Stake amount
    #[arg(long, value_name = "AMOUNT")]
    pub stake_amount: Option<String>,

    /// Fee
    #[arg(long, value_name = "FLOAT")]
    pub fee: Option<f64>,

    /// Pairs
    #[arg(short, long, value_name = "PAIR")]
    pub pairs: Vec<String>,

    /// Strategy
    #[arg(short, long, value_name = "NAME")]
    pub strategy: Option<String>,

    /// Strategy path
    #[arg(long, value_name = "PATH")]
    pub strategy_path: Option<PathBuf>,
}

// Hyperopt command arguments
#[derive(Parser, Debug)]
pub struct HyperoptArgs {
    /// Timeframe
    #[arg(short, long, value_name = "TIMEFRAME")]
    pub timeframe: Option<String>,

    /// Timerange
    #[arg(long, value_name = "TIMERANGE")]
    pub timerange: Option<String>,

    /// Max open trades
    #[arg(long, value_name = "INT")]
    pub max_open_trades: Option<i32>,

    /// Stake amount
    #[arg(long, value_name = "AMOUNT")]
    pub stake_amount: Option<String>,

    /// Fee
    #[arg(long, value_name = "FLOAT")]
    pub fee: Option<f64>,

    /// Pairs
    #[arg(short, long, value_name = "PAIR")]
    pub pairs: Vec<String>,

    /// Hyperopt path
    #[arg(long, value_name = "PATH")]
    pub hyperopt_path: Option<PathBuf>,

    /// Enable position stacking
    #[arg(long)]
    pub enable_position_stacking: bool,

    /// Enable protections
    #[arg(long)]
    pub enable_protections: bool,

    /// Dry run wallet
    #[arg(long, value_name = "FLOAT")]
    pub dry_run_wallet: Option<f64>,

    /// Timeframe detail
    #[arg(long, value_name = "TIMEFRAME")]
    pub timeframe_detail: Option<String>,

    /// Epochs
    #[arg(short, long, value_name = "INT")]
    pub epochs: Option<i32>,

    /// Spaces
    #[arg(long, value_name = "SPACE")]
    pub spaces: Vec<String>,

    /// Print all
    #[arg(long)]
    pub print_all: bool,

    /// Print JSON
    #[arg(long)]
    pub print_json: bool,

    /// Job workers
    #[arg(short, long, value_name = "JOBS")]
    pub job_workers: Option<i32>,

    /// Random state
    #[arg(long, value_name = "INT")]
    pub random_state: Option<i32>,

    /// Min trades
    #[arg(long, value_name = "INT")]
    pub min_trades: Option<i32>,

    /// Hyperopt loss
    #[arg(long, value_name = "NAME")]
    pub hyperopt_loss: Option<String>,

    /// Disable param export
    #[arg(long)]
    pub disable_param_export: bool,

    /// Hyperopt ignore missing space
    #[arg(long)]
    pub hyperopt_ignore_missing_space: bool,

    /// Analyze per epoch
    #[arg(long)]
    pub analyze_per_epoch: bool,

    /// Early stop
    #[arg(long, value_name = "INT")]
    pub early_stop: Option<i32>,

    /// Strategy
    #[arg(short, long, value_name = "NAME")]
    pub strategy: Option<String>,

    /// Strategy path
    #[arg(long, value_name = "PATH")]
    pub strategy_path: Option<PathBuf>,
}

// Hyperopt-list command arguments
#[derive(Parser, Debug)]
pub struct HyperoptListArgs {
    /// Best results only
    #[arg(long)]
    pub best: bool,

    /// Profitable results only
    #[arg(long)]
    pub profitable: bool,

    /// Min trades filter
    #[arg(long, value_name = "INT")]
    pub min_trades_filter: Option<i32>,

    /// Max trades filter
    #[arg(long, value_name = "INT")]
    pub max_trades_filter: Option<i32>,

    /// Min avg time filter
    #[arg(long, value_name = "INT")]
    pub min_avg_time_filter: Option<i32>,

    /// Max avg time filter
    #[arg(long, value_name = "INT")]
    pub max_avg_time_filter: Option<i32>,

    /// Min avg profit filter
    #[arg(long, value_name = "FLOAT")]
    pub min_avg_profit_filter: Option<f64>,

    /// Max avg profit filter
    #[arg(long, value_name = "FLOAT")]
    pub max_avg_profit_filter: Option<f64>,

    /// Min total profit filter
    #[arg(long, value_name = "FLOAT")]
    pub min_total_profit_filter: Option<f64>,

    /// Max total profit filter
    #[arg(long, value_name = "FLOAT")]
    pub max_total_profit_filter: Option<f64>,

    /// Min objective filter
    #[arg(long, value_name = "FLOAT")]
    pub min_objective_filter: Option<f64>,

    /// Max objective filter
    #[arg(long, value_name = "FLOAT")]
    pub max_objective_filter: Option<f64>,

    /// Print JSON
    #[arg(long)]
    pub print_json: bool,

    /// No details
    #[arg(long)]
    pub no_details: bool,

    /// Hyperopt filename
    #[arg(long, value_name = "FILENAME")]
    pub hyperopt_filename: Option<String>,

    /// Export CSV
    #[arg(long, value_name = "FILE")]
    pub export_csv: Option<String>,
}

// Hyperopt-show command arguments
#[derive(Parser, Debug)]
pub struct HyperoptShowArgs {
    /// Best results only
    #[arg(long)]
    pub best: bool,

    /// Profitable results only
    #[arg(long)]
    pub profitable: bool,

    /// Show index
    #[arg(long, value_name = "INT")]
    pub show_index: Option<i32>,

    /// Print JSON
    #[arg(long)]
    pub print_json: bool,

    /// Hyperopt filename
    #[arg(long, value_name = "FILENAME")]
    pub hyperopt_filename: Option<String>,

    /// No header
    #[arg(long)]
    pub no_header: bool,

    /// Disable param export
    #[arg(long)]
    pub disable_param_export: bool,

    /// Breakdown
    #[arg(long, value_name = "UNIT")]
    pub breakdown: Vec<String>,
}

// Lookahead-analysis command arguments
#[derive(Parser, Debug)]
pub struct LookaheadAnalysisArgs {
    /// Timeframe
    #[arg(short, long, value_name = "TIMEFRAME")]
    pub timeframe: Option<String>,

    /// Timerange
    #[arg(long, value_name = "TIMERANGE")]
    pub timerange: Option<String>,

    /// Data format OHLCV
    #[arg(long, value_name = "FORMAT")]
    pub dataformat_ohlcv: Option<String>,

    /// Max open trades
    #[arg(long, value_name = "INT")]
    pub max_open_trades: Option<i32>,

    /// Stake amount
    #[arg(long, value_name = "AMOUNT")]
    pub stake_amount: Option<String>,

    /// Fee
    #[arg(long, value_name = "FLOAT")]
    pub fee: Option<f64>,

    /// Pairs
    #[arg(short, long, value_name = "PAIR")]
    pub pairs: Vec<String>,

    /// Minimum trade amount
    #[arg(long, value_name = "INT")]
    pub minimum_trade_amount: Option<i32>,

    /// Targeted trade amount
    #[arg(long, value_name = "INT")]
    pub targeted_trade_amount: Option<i32>,

    /// Lookahead analysis export filename
    #[arg(long, value_name = "PATH")]
    pub lookahead_analysis_exportfilename: Option<PathBuf>,

    /// Lookahead allow limit orders
    #[arg(long)]
    pub lookahead_allow_limit_orders: bool,

    /// Strategy
    #[arg(short, long, value_name = "NAME")]
    pub strategy: Option<String>,

    /// Strategy path
    #[arg(long, value_name = "PATH")]
    pub strategy_path: Option<PathBuf>,
}

// Recursive-analysis command arguments
#[derive(Parser, Debug)]
pub struct RecursiveAnalysisArgs {
    /// Timeframe
    #[arg(short, long, value_name = "TIMEFRAME")]
    pub timeframe: Option<String>,

    /// Timerange
    #[arg(long, value_name = "TIMERANGE")]
    pub timerange: Option<String>,

    /// Data format OHLCV
    #[arg(long, value_name = "FORMAT")]
    pub dataformat_ohlcv: Option<String>,

    /// Pairs
    #[arg(short, long, value_name = "PAIR")]
    pub pairs: Vec<String>,

    /// Startup candle
    #[arg(long, value_name = "INT")]
    pub startup_candle: Option<i32>,

    /// Strategy
    #[arg(short, long, value_name = "NAME")]
    pub strategy: Option<String>,

    /// Strategy path
    #[arg(long, value_name = "PATH")]
    pub strategy_path: Option<PathBuf>,
}

// List-exchanges command arguments
#[derive(Parser, Debug)]
pub struct ListExchangesArgs {
    /// Print in one column
    #[arg(short = '1', long)]
    pub one_column: bool,

    /// Print all exchanges
    #[arg(short, long)]
    pub all: bool,

    /// Trading mode
    #[arg(long, value_name = "MODE")]
    pub trading_mode: Option<String>,

    /// DEX exchanges only
    #[arg(long)]
    pub dex_exchanges: bool,
}

// List-markets command arguments
#[derive(Parser, Debug)]
pub struct ListMarketsArgs {
    /// Exchange name
    #[arg(long, value_name = "NAME")]
    pub exchange: Option<String>,

    /// Print list
    #[arg(long)]
    pub print_list: bool,

    /// Print JSON
    #[arg(long)]
    pub print_json: bool,

    /// One column
    #[arg(short = '1', long)]
    pub one_column: bool,

    /// Print CSV
    #[arg(long)]
    pub print_csv: bool,

    /// Base currencies
    #[arg(long, value_name = "CURRENCY")]
    pub base_currencies: Vec<String>,

    /// Quote currencies
    #[arg(long, value_name = "CURRENCY")]
    pub quote_currencies: Vec<String>,

    /// All pairs
    #[arg(long)]
    pub all: bool,

    /// Trading mode
    #[arg(long, value_name = "MODE")]
    pub trading_mode: Option<String>,
}

// List-pairs command arguments
#[derive(Parser, Debug)]
pub struct ListPairsArgs {
    /// Exchange name
    #[arg(long, value_name = "NAME")]
    pub exchange: Option<String>,

    /// Print list
    #[arg(long)]
    pub print_list: bool,

    /// Print JSON
    #[arg(long)]
    pub print_json: bool,

    /// One column
    #[arg(short = '1', long)]
    pub one_column: bool,

    /// Print CSV
    #[arg(long)]
    pub print_csv: bool,

    /// Base currencies
    #[arg(long, value_name = "CURRENCY")]
    pub base_currencies: Vec<String>,

    /// Quote currencies
    #[arg(long, value_name = "CURRENCY")]
    pub quote_currencies: Vec<String>,

    /// All pairs
    #[arg(long)]
    pub all: bool,

    /// Trading mode
    #[arg(long, value_name = "MODE")]
    pub trading_mode: Option<String>,
}

// List-strategies command arguments
#[derive(Parser, Debug)]
pub struct ListStrategiesArgs {
    /// Strategy path
    #[arg(long, value_name = "PATH")]
    pub strategy_path: Option<PathBuf>,

    /// One column
    #[arg(short = '1', long)]
    pub one_column: bool,

    /// Recursive strategy search
    #[arg(long)]
    pub recursive_strategy_search: bool,
}

// List-timeframes command arguments
#[derive(Parser, Debug)]
pub struct ListTimeframesArgs {
    /// Exchange name
    #[arg(long, value_name = "NAME")]
    pub exchange: Option<String>,

    /// One column
    #[arg(short = '1', long)]
    pub one_column: bool,

    /// Trading mode
    #[arg(long, value_name = "MODE")]
    pub trading_mode: Option<String>,
}

// List-hyperopt-loss command arguments
#[derive(Parser, Debug)]
pub struct ListHyperoptLossArgs {
    /// Hyperopt path
    #[arg(long, value_name = "PATH")]
    pub hyperopt_path: Option<PathBuf>,

    /// One column
    #[arg(short = '1', long)]
    pub one_column: bool,
}

// List-freqaimodels command arguments
#[derive(Parser, Debug)]
pub struct ListFreqaimodelsArgs {
    /// FreqAI model path
    #[arg(long, value_name = "PATH")]
    pub freqaimodel_path: Option<PathBuf>,

    /// One column
    #[arg(short = '1', long)]
    pub one_column: bool,
}

// Show-trades command arguments
#[derive(Parser, Debug)]
pub struct ShowTradesArgs {
    /// Database URL
    #[arg(long, value_name = "PATH")]
    pub db_url: Option<String>,

    /// Trade IDs
    #[arg(long, value_name = "ID")]
    pub trade_ids: Vec<i64>,

    /// Print JSON
    #[arg(long)]
    pub print_json: bool,
}

// Test-pairlist command arguments
#[derive(Parser, Debug)]
pub struct TestPairlistArgs {
    /// Quote currencies
    #[arg(long, value_name = "CURRENCY")]
    pub quote_currencies: Vec<String>,

    /// One column
    #[arg(short = '1', long)]
    pub one_column: bool,

    /// Print JSON
    #[arg(long)]
    pub print_json: bool,

    /// Exchange name
    #[arg(long, value_name = "NAME")]
    pub exchange: Option<String>,
}

// Convert-db command arguments
#[derive(Parser, Debug)]
pub struct ConvertDbArgs {
    /// Database URL
    #[arg(long, value_name = "PATH")]
    pub db_url: Option<String>,

    /// Source database URL
    #[arg(long, value_name = "PATH")]
    pub db_url_from: Option<String>,
}

// Install-ui command arguments
#[derive(Parser, Debug)]
pub struct InstallUiArgs {
    /// Erase UI only
    #[arg(long)]
    pub erase_ui_only: bool,

    /// UI prerelease
    #[arg(long)]
    pub ui_prerelease: bool,

    /// UI version
    #[arg(long, value_name = "VERSION")]
    pub ui_version: Option<String>,
}

// Strategy-updater command arguments
#[derive(Parser, Debug)]
pub struct StrategyUpdaterArgs {
    /// Strategy list
    #[arg(long, value_name = "NAME")]
    pub strategy_list: Vec<String>,

    /// Strategy path
    #[arg(long, value_name = "PATH")]
    pub strategy_path: Option<PathBuf>,

    /// Recursive strategy search
    #[arg(long)]
    pub recursive_strategy_search: bool,
}

// Webserver command arguments
#[derive(Parser, Debug)]
pub struct WebserverArgs {
    /// Host to bind
    #[arg(long, default_value = "127.0.0.1")]
    pub host: String,

    /// Port to listen
    #[arg(long, default_value = "8080")]
    pub port: u16,
}
