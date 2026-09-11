pub mod pairlist;
pub mod protection;

// Pairlist / protection 插件实现。
//
// 注意：这两个目录下只有其 `mod.rs` 中列出的模块参与编译。
// 尚未接入构建的半成品实现已统一移至 `crates/zuoyou-trade/src/plugins/wip/`，
// 需要时逐个并入并修复（详见该目录 README）。
pub mod pairlist_impl;
pub mod protection_impl;

pub use pairlist_impl::manager::PairlistManager;
pub use protection_impl::manager::ProtectionManager;
