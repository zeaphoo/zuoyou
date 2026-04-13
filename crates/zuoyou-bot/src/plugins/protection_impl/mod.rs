// Module exports for protection implementations

mod advanced_protections;
mod interface;
mod manager;
pub mod cooldown;
pub mod low_profit;
pub mod max_drawdown;
pub mod stop_duration;
pub mod stoploss_guard;

pub use advanced_protections::{
    StoplossGuard,
    MaxDrawdownProtection,
    LowProfitPairs,
    AdvancedCooldown,
};
pub use cooldown::CooldownProtection;
pub use interface::{IProtection, ProtectionReturn};
pub use low_profit::LowProfitPairs;
pub use manager::{
    ProtectionManager,
    ProtectionStats,
    ProtectionHistoryEntry,
    ProtectionSummaryReport,
    PairLockStats,
};
pub use max_drawdown::{MaxDrawdownProtection, DrawdownMode};
pub use stop_duration::{StopDuration, GlobalStop, LookbackPeriod};
pub use stoploss_guard::StoplossGuard;
