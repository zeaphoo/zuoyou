use std::fmt;

/// Bot application states
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[allow(non_camel_case_types)]
pub enum State {
    RUNNING = 1,
    PAUSED = 2,
    STOPPED = 3,
    RELOAD_CONFIG = 4,
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", format!("{:?}", self).to_lowercase())
    }
}

/// Trading mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[derive(Default)]
pub enum TradingMode {
    #[serde(rename = "spot")]
    #[default]
    SPOT,
    #[serde(rename = "margin")]
    MARGIN,
    #[serde(rename = "futures")]
    FUTURES,
}

impl fmt::Display for TradingMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TradingMode::SPOT => write!(f, "spot"),
            TradingMode::MARGIN => write!(f, "margin"),
            TradingMode::FUTURES => write!(f, "futures"),
        }
    }
}

/// Margin mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[derive(Default)]
pub enum MarginMode {
    #[serde(rename = "")]
    #[default]
    NONE,
    #[serde(rename = "isolated")]
    ISOLATED,
    #[serde(rename = "cross")]
    CROSS,
}

impl fmt::Display for MarginMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MarginMode::NONE => write!(f, ""),
            MarginMode::ISOLATED => write!(f, "isolated"),
            MarginMode::CROSS => write!(f, "cross"),
        }
    }
}

/// Signal direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SignalDirection {
    LONG,
    SHORT,
}

impl fmt::Display for SignalDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SignalDirection::LONG => write!(f, "long"),
            SignalDirection::SHORT => write!(f, "short"),
        }
    }
}

/// Order side (Buy/Sell)
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BuySell {
    BUY,
    SELL,
}

impl fmt::Display for BuySell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuySell::BUY => write!(f, "buy"),
            BuySell::SELL => write!(f, "sell"),
        }
    }
}

/// Entry/Exit
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum EntryExit {
    ENTRY,
    EXIT,
}

impl fmt::Display for EntryExit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EntryExit::ENTRY => write!(f, "entry"),
            EntryExit::EXIT => write!(f, "exit"),
        }
    }
}

/// Maker/Taker
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MakerTaker {
    MAKER,
    TAKER,
}

impl fmt::Display for MakerTaker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MakerTaker::MAKER => write!(f, "maker"),
            MakerTaker::TAKER => write!(f, "taker"),
        }
    }
}

/// Bid/Ask
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BidAsk {
    BID,
    ASK,
}

impl fmt::Display for BidAsk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BidAsk::BID => write!(f, "bid"),
            BidAsk::ASK => write!(f, "ask"),
        }
    }
}

/// OrderBook side
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OBLiteral {
    BIDS,
    ASKS,
}

impl fmt::Display for OBLiteral {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OBLiteral::BIDS => write!(f, "bids"),
            OBLiteral::ASKS => write!(f, "asks"),
        }
    }
}

/// Exit type
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[allow(non_camel_case_types)]
pub enum ExitType {
    ROI,
    STOP_LOSS,
    TRAILING_STOP_LOSS,
    EXIT_SIGNAL,
    FORCE_EXIT,
    EMERGENCY_EXIT,
    SWAP,
    TRAILING_STOP_LOSS_ON_EXIT,
    CUSTOM_EXIT,
    LIQUIDATION,
}

impl fmt::Display for ExitType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExitType::ROI => write!(f, "roi"),
            ExitType::STOP_LOSS => write!(f, "stop_loss"),
            ExitType::TRAILING_STOP_LOSS => write!(f, "trailing_stop_loss"),
            ExitType::EXIT_SIGNAL => write!(f, "exit_signal"),
            ExitType::FORCE_EXIT => write!(f, "force_exit"),
            ExitType::EMERGENCY_EXIT => write!(f, "emergency_exit"),
            ExitType::SWAP => write!(f, "swap"),
            ExitType::TRAILING_STOP_LOSS_ON_EXIT => write!(f, "trailing_stop_loss_on_exit"),
            ExitType::CUSTOM_EXIT => write!(f, "custom_exit"),
            ExitType::LIQUIDATION => write!(f, "liquidation"),
        }
    }
}

/// Candle type
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[allow(non_camel_case_types)]
pub enum CandleType {
    #[serde(rename = "spot")]
    SPOT,
    #[serde(rename = "futures")]
    FUTURES,
    #[serde(rename = "mark")]
    MARK,
    #[serde(rename = "index")]
    INDEX,
    #[serde(rename = "premiumIndex")]
    PREMIUM_INDEX,
}

impl fmt::Display for CandleType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CandleType::SPOT => write!(f, "spot"),
            CandleType::FUTURES => write!(f, "futures"),
            CandleType::MARK => write!(f, "mark"),
            CandleType::INDEX => write!(f, "index"),
            CandleType::PREMIUM_INDEX => write!(f, "premiumIndex"),
        }
    }
}

impl Default for CandleType {
    fn default() -> Self {
        CandleType::SPOT
    }
}

/// RPC Message type
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[allow(non_camel_case_types)]
pub enum RPCMessageType {
    STATUS,
    WARNING,
    EXCEPTION,
    STARTUP,
    ENTRY,
    ENTRY_FILL,
    ENTRY_CANCEL,
    EXIT,
    EXIT_FILL,
    EXIT_CANCEL,
    PROTECTION_TRIGGER,
    PROTECTION_TRIGGER_GLOBAL,
    STRATEGY_MSG,
    WHITELIST,
    ANALYZED_DF,
    NEW_CANDLE,
}

impl fmt::Display for RPCMessageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RPCMessageType::STATUS => write!(f, "status"),
            RPCMessageType::WARNING => write!(f, "warning"),
            RPCMessageType::EXCEPTION => write!(f, "exception"),
            RPCMessageType::STARTUP => write!(f, "startup"),
            RPCMessageType::ENTRY => write!(f, "entry"),
            RPCMessageType::ENTRY_FILL => write!(f, "entry_fill"),
            RPCMessageType::ENTRY_CANCEL => write!(f, "entry_cancel"),
            RPCMessageType::EXIT => write!(f, "exit"),
            RPCMessageType::EXIT_FILL => write!(f, "exit_fill"),
            RPCMessageType::EXIT_CANCEL => write!(f, "exit_cancel"),
            RPCMessageType::PROTECTION_TRIGGER => write!(f, "protection_trigger"),
            RPCMessageType::PROTECTION_TRIGGER_GLOBAL => write!(f, "protection_trigger_global"),
            RPCMessageType::STRATEGY_MSG => write!(f, "strategy_msg"),
            RPCMessageType::WHITELIST => write!(f, "whitelist"),
            RPCMessageType::ANALYZED_DF => write!(f, "analyzed_df"),
            RPCMessageType::NEW_CANDLE => write!(f, "new_candle"),
        }
    }
}

/// RPC Request type for WebSocket consumers
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[allow(non_camel_case_types)]
pub enum RPCRequestType {
    SUBSCRIBE,
    WHITELIST,
    ANALYZED_DF,
}

impl fmt::Display for RPCRequestType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RPCRequestType::SUBSCRIBE => write!(f, "subscribe"),
            RPCRequestType::WHITELIST => write!(f, "whitelist"),
            RPCRequestType::ANALYZED_DF => write!(f, "analyzed_df"),
        }
    }
}

/// Messages that should not be echoed
pub const NO_ECHO_MESSAGES: &[RPCMessageType] = &[
    RPCMessageType::ANALYZED_DF,
    RPCMessageType::WHITELIST,
    RPCMessageType::NEW_CANDLE,
];

/// Run mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[derive(Default)]
#[allow(non_camel_case_types)]
pub enum RunMode {
    #[serde(rename = "live")]
    LIVE,
    #[serde(rename = "dry_run")]
    DRY_RUN,
    #[serde(rename = "backtest")]
    BACKTEST,
    #[serde(rename = "hyperopt")]
    HYPEROPT,
    #[serde(rename = "util_exchange")]
    UTIL_EXCHANGE,
    #[serde(rename = "util_no_exchange")]
    UTIL_NO_EXCHANGE,
    #[serde(rename = "plot")]
    PLOT,
    #[serde(rename = "webserver")]
    WEBSERVER,
    #[serde(rename = "other")]
    #[default]
    OTHER,
}

impl fmt::Display for RunMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunMode::LIVE => write!(f, "live"),
            RunMode::DRY_RUN => write!(f, "dry_run"),
            RunMode::BACKTEST => write!(f, "backtest"),
            RunMode::HYPEROPT => write!(f, "hyperopt"),
            RunMode::UTIL_EXCHANGE => write!(f, "util_exchange"),
            RunMode::UTIL_NO_EXCHANGE => write!(f, "util_no_exchange"),
            RunMode::PLOT => write!(f, "plot"),
            RunMode::WEBSERVER => write!(f, "webserver"),
            RunMode::OTHER => write!(f, "other"),
        }
    }
}

/// Trade modes
pub const TRADE_MODES: &[RunMode] = &[RunMode::LIVE, RunMode::DRY_RUN];

/// Optimize modes
pub const OPTIMIZE_MODES: &[RunMode] = &[RunMode::BACKTEST, RunMode::HYPEROPT];

/// Non-util modes
pub const NON_UTIL_MODES: &[RunMode] = &[RunMode::LIVE, RunMode::DRY_RUN, RunMode::BACKTEST, RunMode::HYPEROPT];

/// Backtest state
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BacktestState {
    STARTING,
    RUNNING,
    STOPPED,
}

/// Hyperopt state
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum HyperoptState {
    STARTING,
    RUNNING,
    STOPPED,
}

/// Price type
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PriceType {
    LAST,
    MARK,
    INDEX,
}

impl fmt::Display for PriceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PriceType::LAST => write!(f, "last"),
            PriceType::MARK => write!(f, "mark"),
            PriceType::INDEX => write!(f, "index"),
        }
    }
}

/// Signal type
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SignalType {
    ENTER,
    EXIT,
}

impl fmt::Display for SignalType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SignalType::ENTER => write!(f, "enter"),
            SignalType::EXIT => write!(f, "exit"),
        }
    }
}

/// Signal tag type
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SignalTagType {
    ENTER,
    EXIT,
}

impl fmt::Display for SignalTagType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SignalTagType::ENTER => write!(f, "enter"),
            SignalTagType::EXIT => write!(f, "exit"),
        }
    }
}

/// Market direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[derive(Default)]
pub enum MarketDirection {
    #[default]
    NONE,
    LONG,
    SHORT,
}

impl fmt::Display for MarketDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MarketDirection::NONE => write!(f, "none"),
            MarketDirection::LONG => write!(f, "long"),
            MarketDirection::SHORT => write!(f, "short"),
        }
    }
}

/// Order type values
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OrderTypeValues {
    LIMIT,
    MARKET,
}

impl fmt::Display for OrderTypeValues {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderTypeValues::LIMIT => write!(f, "limit"),
            OrderTypeValues::MARKET => write!(f, "market"),
        }
    }
}

/// Exit check tuple
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExitCheckTuple {
    pub exit_type: ExitType,
    pub exit_reason: Option<String>,
}

impl ExitCheckTuple {
    pub fn new(exit_type: ExitType, exit_reason: Option<String>) -> Self {
        Self {
            exit_type,
            exit_reason,
        }
    }
}

