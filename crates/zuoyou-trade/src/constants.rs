/// API Version
/// Pre-1.1, no version was provided
/// Version increments should happen in "small" steps (1.1, 1.12, ...) unless big changes happen.
pub const API_VERSION: f32 = 2.47;

/// Documentation link
pub const DOCS_LINK: &str = "https://zuoyou-trade.readthedocs.io";

/// Default configuration file name
pub const DEFAULT_CONFIG: &str = "config.json";

/// Process throttle seconds
pub const PROCESS_THROTTLE_SECS: u64 = 5;

/// Retry timeout in seconds
pub const RETRY_TIMEOUT: u64 = 30;

/// Hyperopt default epochs
pub const HYPEROPT_EPOCH: i32 = 100;

/// Timeout units
pub const TIMEOUT_UNITS: &[&str] = &["minutes", "seconds"];

/// Export options for backtest
pub const EXPORT_OPTIONS: &[&str] = &["none", "trades", "signals"];

/// Default database URLs
pub const DEFAULT_DB_PROD_URL: &str = "sqlite:///tradesv3.sqlite";
pub const DEFAULT_DB_DRYRUN_URL: &str = "sqlite:///tradesv3.dryrun.sqlite";

/// Unlimited stake amount
pub const UNLIMITED_STAKE_AMOUNT: &str = "unlimited";

/// Default amount reserve percent
pub const DEFAULT_AMOUNT_RESERVE_PERCENT: f64 = 0.05;

/// Required order TIF fields
pub const REQUIRED_ORDERTIF: &[&str] = &["entry", "exit"];

/// Required order types
pub const REQUIRED_ORDERTYPES: &[&str] = &["entry", "exit", "stoploss", "stoploss_on_exchange"];

/// Pricing sides
pub const PRICING_SIDES: &[&str] = &["ask", "bid", "same", "other"];

/// Order type possibilities
pub const ORDERTYPE_POSSIBILITIES: &[&str] = &["limit", "market"];

/// Order TIF possibilities
pub const ORDERTIF_POSSIBILITIES: &[&str] = &["GTC", "FOK", "IOC", "PO", "gtc", "fok", "ioc", "po"];

/// Stoploss price types
pub const STOPLOSS_PRICE_TYPES: &[&str] = &["last", "mark", "index"];

/// Hyperopt loss builtin functions
pub const HYPEROPT_LOSS_BUILTIN: &[&str] = &[
    "ShortTradeDurHyperOptLoss",
    "OnlyProfitHyperOptLoss",
    "SharpeHyperOptLoss",
    "SharpeHyperOptLossDaily",
    "SortinoHyperOptLoss",
    "SortinoHyperOptLossDaily",
    "CalmarHyperOptLoss",
    "MaxDrawDownHyperOptLoss",
    "MaxDrawDownRelativeHyperOptLoss",
    "MaxDrawDownPerPairHyperOptLoss",
    "ProfitDrawDownHyperOptLoss",
    "MultiMetricHyperOptLoss",
];

/// Hyperopt builtin spaces
pub const HYPEROPT_BUILTIN_SPACES: &[&str] = &[
    "buy", "sell", "enter", "exit", "roi", "stoploss", "trailing", "protection", "trades",
];

/// Available pairlists
pub const AVAILABLE_PAIRLISTS: &[&str] = &[
    "StaticPairList",
    "VolumePairList",
    "PercentChangePairList",
    "ProducerPairList",
    "RemotePairList",
    "MarketCapPairList",
    "CrossMarketPairList",
    "AgeFilter",
    "DelistFilter",
    "FullTradesFilter",
    "OffsetFilter",
    "PerformanceFilter",
    "PrecisionFilter",
    "PriceFilter",
    "RangeStabilityFilter",
    "ShuffleFilter",
    "SpreadFilter",
    "VolatilityFilter",
];

/// Available data handlers
pub const AVAILABLE_DATAHANDLERS: &[&str] = &["json", "jsongz", "feather", "parquet"];

/// Backtest breakdowns
pub const BACKTEST_BREAKDOWNS: &[&str] = &["day", "week", "month", "year", "weekday"];

/// Backtest cache age options
pub const BACKTEST_CACHE_AGE: &[&str] = &["none", "day", "week", "month"];

/// Default backtest cache
pub const BACKTEST_CACHE_DEFAULT: &str = "day";

/// Dry run wallet default
pub const DRY_RUN_WALLET: f64 = 1000.0;

/// Datetime print format
pub const DATETIME_PRINT_FORMAT: &str = "%Y-%m-%d %H:%M:%S";

/// Math close precision
pub const MATH_CLOSE_PREC: f64 = 1e-14;

/// Default dataframe columns
pub const DEFAULT_DATAFRAME_COLUMNS: &[&str] = &["date", "open", "high", "low", "close", "volume"];

/// Default trades columns
pub const DEFAULT_TRADES_COLUMNS: &[&str] = &["timestamp", "id", "type", "side", "price", "amount", "cost"];

/// Trading modes
pub const TRADING_MODES: &[&str] = &["spot", "margin", "futures"];

/// Margin modes
pub const MARGIN_MODES: &[&str] = &["cross", "isolated", ""];

/// Last backtest result filename
pub const LAST_BT_RESULT_FN: &str = ".last_result.json";

/// Hyperopt file version key
pub const FTHYPT_FILEVERSION: &str = "fthypt_fileversion";

/// User path constants
pub const USERPATH_HYPEROPTS: &str = "hyperopts";
pub const USERPATH_STRATEGIES: &str = "strategies";
pub const USERPATH_NOTEBOOKS: &str = "notebooks";
pub const USERPATH_FREQAIMODELS: &str = "freqaimodels";

/// Telegram setting options
pub const TELEGRAM_SETTING_OPTIONS: &[&str] = &["on", "off", "silent"];

/// Webhook format options
pub const WEBHOOK_FORMAT_OPTIONS: &[&str] = &["form", "json", "raw"];

/// Full dataframe threshold
pub const FULL_DATAFRAME_THRESHOLD: i32 = 100;

/// Custom tag max length
pub const CUSTOM_TAG_MAX_LENGTH: usize = 255;

/// Download data timeframes
pub const DL_DATA_TIMEFRAMES: &[&str] = &["1m", "5m"];

/// Environment variable prefix
pub const ENV_VAR_PREFIX: &str = "ZUOYOU__";

/// Canceled exchange states
pub const CANCELED_EXCHANGE_STATES: &[&str] = &["cancelled", "canceled", "expired", "rejected"];

/// Non-open exchange states
pub const NON_OPEN_EXCHANGE_STATES: &[&str] = &["cancelled", "canceled", "expired", "rejected", "closed"];

/// Decimal per coin fallback
pub const DECIMAL_PER_COIN_FALLBACK: i32 = 3;

/// Decimals per coin
pub const DECIMALS_PER_COIN: &[(&str, i32)] = &[
    ("BTC", 8),
    ("ETH", 5),
];

/// Dust per coin
pub const DUST_PER_COIN: &[(&str, f64)] = &[
    ("BTC", 0.0001),
    ("ETH", 0.01),
];

/// Supported fiat currencies
pub const SUPPORTED_FIAT: &[&str] = &[
    "AUD", "BRL", "CAD", "CHF", "CLP", "CNY", "CZK", "DKK", "EUR", "GBP",
    "HKD", "HUF", "IDR", "ILS", "INR", "JPY", "KRW", "MXN", "MYR", "NOK",
    "NZD", "PHP", "PKR", "PLN", "RUB", "UAH", "SEK", "SGD", "THB", "TRY",
    "TWD", "ZAR", "USD", "BTC", "ETH", "XRP", "LTC", "BCH", "BNB", "",
];

/// Cancel reasons
pub const CANCEL_REASON_TIMEOUT: &str = "cancelled due to timeout";
pub const CANCEL_REASON_PARTIALLY_FILLED_KEEP_OPEN: &str = "partially filled - keeping order open";
pub const CANCEL_REASON_PARTIALLY_FILLED: &str = "partially filled";
pub const CANCEL_REASON_FULLY_CANCELLED: &str = "fully cancelled";
pub const CANCEL_REASON_ALL_CANCELLED: &str = "cancelled (all unfilled and partially filled open orders cancelled)";
pub const CANCEL_REASON_CANCELLED_ON_EXCHANGE: &str = "cancelled on exchange";
pub const CANCEL_REASON_FORCE_EXIT: &str = "forcesold";
pub const CANCEL_REASON_REPLACE: &str = "cancelled to be replaced by new limit order";
pub const CANCEL_REASON_REPLACE_FAILED: &str = "failed to replace order, deleting Trade";
pub const CANCEL_REASON_USER_CANCEL: &str = "user requested order cancel";

/// Default stake amount
pub const DEFAULT_STAKE_AMOUNT: &str = "unlimited";

/// Default timeframe
pub const DEFAULT_TIMEFRAME: &str = "5m";

/// Default max open trades
pub const DEFAULT_MAX_OPEN_TRADES: usize = 3;

/// Default database URL (backward compatibility)
pub const DEFAULT_DB_URL: &str = DEFAULT_DB_PROD_URL;

/// Supported exchanges
pub const SUPPORTED_EXCHANGES: &[&str] = &["binance", "bybit", "okx", "gate", "bitget"];

/// Version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Pair prefixes for low-priced coins
pub const PAIR_PREFIXES: &[&str] = &["1000", "1000000", "1M", "K"];
