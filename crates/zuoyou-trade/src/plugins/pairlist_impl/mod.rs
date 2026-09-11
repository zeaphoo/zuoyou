//! Pairlist implementations that are part of the build.
//!
//! 本文件是 `pairlist_impl` 的**唯一权威模块清单**（此前 `plugins/mod.rs` 用内联模块
//! 声明，导致本文件从未被读取、且目录下 10 个实现文件从未参与编译）。
//!
//! 未接入构建的实现已移至 `src/plugins/wip/pairlist/`，需要时再逐个并入：
//! `advanced_filters.rs`、`advanced_pairlist.rs`、`additional_filters.rs`、
//! `filters_extended.rs`、`range_stability.rs`、`market_cap.rs`、`percent_change.rs`、
//! `cross_market.rs`、`producer.rs`、`remote.rs`。

pub mod filters;
pub mod interface;
pub mod manager;
pub mod static_list;
pub mod volume_list;

pub use filters::{
    OffsetFilter, PerformanceFilter, PrecisionFilter, PriceFilter, ShuffleFilter, SpreadFilter,
    VolatilityFilter,
};
pub use interface::{IPairList, SupportsBacktesting, Tickers};
pub use manager::{FilterStats, PairlistManager, PairlistPerformanceReport, PairlistStats};
pub use static_list::StaticPairList;
pub use volume_list::VolumePairList;
