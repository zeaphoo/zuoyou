pub mod pairlist;
pub mod protection;

// Pairlist submodules
pub mod pairlist_impl {
    pub mod interface;
    pub mod manager;
    pub mod static_list;
    pub mod volume_list;
    pub mod filters;
}

// Protection submodules
pub mod protection_impl {
    pub mod interface;
    pub mod manager;
    pub mod stoploss_guard;
    pub mod max_drawdown;
    pub mod cooldown;
    pub mod low_profit;
}

pub use pairlist_impl::manager::PairlistManager;
pub use protection_impl::manager::ProtectionManager;