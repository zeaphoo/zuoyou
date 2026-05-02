// Module exports for pairlist implementations

mod additional_filters;
mod advanced_pairlist;
mod interface;
mod filters_extended;
pub mod manager;
pub mod percent_change;
pub mod range_stability;
pub mod static_list;
pub mod volume_list;

pub use additional_filters::{
    PriceFilter,
    SpreadFilter,
    ShuffleFilter,
    ShuffleFrequency,
};
pub use advanced_pairlist::{
    PrecisionFilter,
    AgeFilter,
    MarketCapPairList,
    FullTradesFilter,
    PerformanceFilter,
};
pub use filters_extended::{
    AgeFilter as ExtendedAgeFilter,
    PairData,
    FilterResult,
    SpreadFilter as ExtendedSpreadFilter,
    PriceFilter as ExtendedPriceFilter,
    PrecisionFilter as ExtendedPrecisionFilter,
    PerformanceFilter as ExtendedPerformanceFilter,
    ShuffleFilter as ExtendedShuffleFilter,
    OffsetFilter,
    DelistFilter,
    FullTradesFilter as ExtendedFullTradesFilter,
    VolumeFilter as ExtendedVolumeFilter,
};
pub use interface::{IPairList, Tickers, SupportsBacktesting};
pub use manager::{
    PairlistManager,
    PairlistStats,
    FilterStats,
    PairlistPerformanceReport,
};
pub use percent_change::PercentChangePairList;
pub use range_stability::RangeStabilityFilter;
pub use static_list::StaticPairList;
pub use volume_list::VolumePairList;

pub mod market_cap;
pub mod cross_market;
pub mod producer;
pub mod remote;

pub use market_cap::{MarketCapPairList, MarketCapConfig};
pub use cross_market::{CrossMarketPairList, CrossMarketConfig};
pub use producer::{ProducerPairList, ProducerConfig};
pub use remote::{RemotePairList, RemoteConfig};
