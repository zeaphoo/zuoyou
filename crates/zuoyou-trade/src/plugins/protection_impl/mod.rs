//! Protection implementations that are part of the build.
//!
//! 本文件是 `protection_impl` 的**唯一权威模块清单**（此前 `plugins/mod.rs` 用内联模块
//! 声明，导致本文件从未被读取；旧文件里的 `cooldown::CooldownProtection`、
//! `max_drawdown::MaxDrawdownProtection` 等符号在实现文件中并不存在，一旦被读取即无法编译）。
//!
//! 未接入构建的实现已移至 `src/plugins/wip/protection/`，需要时再逐个并入：
//! `advanced_protections.rs`、`stop_duration.rs`。

pub mod cooldown;
pub mod interface;
pub mod low_profit;
pub mod manager;
pub mod max_drawdown;
pub mod stoploss_guard;

pub use cooldown::CooldownPeriod;
pub use interface::{IProtection, ProtectionReturn};
pub use low_profit::LowProfitPairs;
pub use manager::{
    PairLockStats, ProtectionHistoryEntry, ProtectionManager, ProtectionStats,
    ProtectionSummaryReport,
};
pub use max_drawdown::{DrawdownMode, MaxDrawdown};
pub use stoploss_guard::StoplossGuard;
