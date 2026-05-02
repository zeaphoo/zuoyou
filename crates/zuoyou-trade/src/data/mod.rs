pub mod history;
pub mod converter;
pub mod downloader;
pub mod loader;
pub mod informative;
pub mod formats;
pub mod validation;
pub mod dataprovider;
pub mod lister;
pub mod data_management;
pub mod dataprovider_enhanced;

pub use downloader::DataDownloader;
pub use loader::DataLoader;
pub use converter::{DataConverter, DataStats};
pub use informative::{
    InformativeManager, 
    InformativePairs, 
    InformativeKey, 
    InformativeStats,
    InformativePairsMerger,
    MergedOHLCV,
    MultiMergedOHLCV,
};
pub use formats::{DataFormat, DataFormatHandler, detect_format};
pub use validation::{DataValidator, ValidationResult, FillStrategy, DataIssue, IssueType};
pub use dataprovider::{DataProvider, DataProviderConfig, RunMode, CandleType};
pub use lister::{DataLister, ListConfig, PairDataInfo, TradingMode};
pub use data_management::{
    TradeData,
    TimeRange,
    TradesToOhlcvConverter,
    DataSlicer,
    GapDetector,
    GapStatistics,
    DataQualityChecker,
    DataQualityReport,
    StartupPeriodHandler,
};
pub use dataprovider_enhanced::{
    EnhancedDataProvider,
    AnalyzedDataFrame,
    DataFrameCacheEntry,
    DataFrameEvent,
    DataFrameEventHandler,
    DataFrameCacheStats,
};

pub mod entryexitanalysis;
pub mod metrics;

pub use entryexitanalysis::{analyze_entries_exits, EntryExitAnalysis};
pub use metrics::{calculate_metrics, TradingMetrics};
