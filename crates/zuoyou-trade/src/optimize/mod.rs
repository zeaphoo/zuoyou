pub mod backtest;
pub mod hyperopt;
pub mod reports;
pub mod metrics;
pub mod export;
pub mod cache;
pub mod multi_strategy;
pub mod hyperopt_params;
pub mod hyperopt_loss;
pub mod hyperopt_parallel;
pub mod advanced_hyperopt;

pub use hyperopt::{HyperoptEngine, HyperoptConfig, HyperoptEpochResult, HyperoptMetrics, HyperoptParam, ParamType, INITIAL_POINTS, MAX_LOSS, DEFAULT_MIN_TRADES, build_default_spaces, format_results_explanation};

pub use export::{BacktestExporter, ExportFormat};
pub use cache::{BacktestCache, CacheStats};
pub use multi_strategy::{MultiStrategyEngine, MultiStrategyConfig, StrategyComparison, MultiStrategyResult};
pub use hyperopt_params::{HyperoptSpace, HyperoptParameter, ParameterType, SpaceType, Distribution, SampledParameters, ParameterSampler, ParameterConstraint};
pub use hyperopt_loss::{
    HyperoptLossFunction, LossResult, LossMetrics, LossFunctionRegistry, LossFunctionBuilder,
    DefaultLossFunction, SharpeRatioLossFunction, SortinoRatioLossFunction,
    ProfitDrawdownLossFunction, WinRateLossFunction, ProfitOnlyLossFunction,
    ConservativeLossFunction, AggressiveLossFunction
};
pub use hyperopt_parallel::{ParallelHyperoptEngine, ParallelHyperoptBuilder, ParallelStats, WorkerResult};
pub use advanced_hyperopt::{
    OptunaIntegration,
    OptunaSampler,
    StudyDirection,
    AdvancedSpaceDefinition,
    SpaceParameter,
    HyperoptCacheManager,
    HyperoptCacheStats,
    EpochsManager,
    EarlyStoppingManager,
    DetailedHyperoptOutput,
    EpochDetail,
    EpochAnalyzer,
    EpochAnalysis,
    HyperoptExporter,
    HyperoptExportFormat,
    HyperoptExportData,
};

pub mod lookahead_analysis;
pub mod recursive_analysis;
pub mod hyperopt_loss_functions;

pub use lookahead_analysis::{check_lookahead_bias, check_indicator_lookahead};
pub use recursive_analysis::{check_recursive_bias, calculate_startup_period};
pub use hyperopt_loss_functions::{

    loss_profit_drawdown,
    loss_sharpe,
    loss_sortino,
    loss_calmar,
    loss_max_drawdown,
    loss_only_profit,
    loss_multi_metric,
    loss_short_trade_dur,
    loss_max_drawdown_relative,
    loss_max_drawdown_per_pair,
};
