pub mod types;
pub mod interface;
pub mod ccxt_adapter;
pub mod trades;
pub mod orderbook;
pub mod funding_rate;
pub mod websocket;
pub mod utils;
pub mod features;
pub mod enhanced;
pub mod exchanges;

pub use types::*;
pub use interface::Exchange;
pub use ccxt_adapter::CcxtAdapter;
pub use trades::{TradesManager, TradeExecution, TradeFee, TradeAnalysis, TradeSummary};
pub use orderbook::{OrderBookManager, OrderBookSnapshot, OrderBookEntry, OrderBookAnalysis};
pub use funding_rate::{FundingRateManager, FundingRateEntry, FundingRateAnalysis, FundingRatePrediction};
pub use websocket::{
    ExchangeWebSocket, WebSocketManager, WebSocketConfig, WebSocketMessageType,
    ExchangeWebSocketMessage, RealTimeData, TickerData, MarketDataEvent, ConnectionState
};
pub use utils::{
    timeframe_to_millis, timeframe_to_minutes,
    price_to_precision, amount_to_precision, calculate_cost,
    validate_symbol, symbol_to_exchange_format, symbol_from_exchange_format,
    calculate_fee, calculate_slippage, calculate_spread, calculate_spread_pct,
    is_valid_order_amount, is_valid_order_cost, calculate_average_price,
    get_min_order_amount, is_liquid_enough, get_price_step,
    floor_to_precision, ceil_to_precision,
};
pub use features::{ExchangeFeatures, ExchangeValidator};
pub use ccxt_adapter::RateLimiter;
pub use enhanced::{EnhancedExchange, EnhancedExchangeFeatures};
pub use exchanges::{
    BinanceExchange, BybitExchange, OKXExchange,
    ExchangeFactory, ExchangeType, ExchangeFeatureInfo,
    BinanceRateLimits, BybitRateLimits, OKXRateLimits,
    BybitPositionMode, BybitLeverageTier,
    OKXInstrumentType, OKXAccountMode,
};
