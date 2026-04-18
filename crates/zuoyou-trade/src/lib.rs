/// Zuoyou Bot - A Rust quantitative trading bot
/// 
/// This library provides a complete trading bot implementation with exchange integration,
/// strategy system, backtesting, and live trading capabilities.

pub mod cli;
pub mod config;
pub mod enums;
pub mod constants;
pub mod errors;
pub mod exchange;
pub mod persistence;
pub mod strategy;
pub mod trade;
pub mod trading;
pub mod wallet;
pub mod plugins;
pub mod data;
pub mod rpc;
pub mod api_server;
pub mod optimize;
pub mod events;
pub mod notifications;
pub mod messaging;
pub mod storage;
pub mod util;
pub mod resolvers;
pub mod backtest;

// Re-export main types
pub use config::Config;
pub use enums::*;
pub use errors::{ZuoyouError, Result};
pub use exchange::Exchange;
pub use trade::ZuoyouTrade;
pub use events::{EventManager, Event, EventType};
pub use notifications::{NotificationManager, Notification, NotificationChannel};
pub use storage::{KeyValueStore, KVEntry, KVStoreStats, TradeDataStore};
