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
