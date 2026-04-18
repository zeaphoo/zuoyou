/// Backtesting module
/// 
/// Provides backtesting functionality compatible with Freqtrade

pub mod engine;
pub mod result;
pub mod data;
pub mod execution;
pub mod advanced_backtest;

pub use engine::BacktestEngine;
pub use result::{BacktestResult, TradeRecord, BacktestStats};
pub use data::BacktestDataProvider;
pub use execution::BacktestExecutionHandler;
pub use advanced_backtest::{
    MultiTimeframeConfig,
    MultiTimeframeData,
    DetailTimeframeAnalyzer,
    SignalAnalysis,
    PositionStackingConfig,
    PositionStackTracker,
    StackedPosition,
    BacktestCacheManager,
    RejectedSignalTracker,
    RejectedSignal,
    RejectionStats,
    SignalCandleTracker,
    SignalCandle,
    BacktestBreakdown,
    TradeRecordExtended,
    DayBreakdown,
    WeekBreakdown,
    MonthBreakdown,
    LiveModelsBacktest,
    PrecisionOrderSimulator,
    OrderValidation,
    BacktestProgressReporter,
    BacktestResultComparator,
    BacktestResultExtended,
    ComparisonResult,
};
