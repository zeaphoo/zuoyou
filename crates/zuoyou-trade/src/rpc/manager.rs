use crate::config::Config;
use crate::errors::Result;
use crate::rpc::types::RPCMessage;
use crate::persistence::models::Trade;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

/// RPC Manager - manages RPC messaging and state
pub struct RPCManager {
    config: Config,
    trades: Arc<RwLock<Vec<Trade>>>,
    running: Arc<RwLock<bool>>,
    message_log: RwLock<Vec<RPCMessage>>,
}

impl RPCManager {
    pub fn new(
        config: Config,
        trades: Arc<RwLock<Vec<Trade>>>,
        running: Arc<RwLock<bool>>,
    ) -> Result<Self> {
        Ok(Self {
            config,
            trades,
            running,
            message_log: RwLock::new(Vec::with_capacity(1000)),
        })
    }

    /// Check if bot is running
    pub async fn is_running(&self) -> bool {
        *self.running.read().await
    }

    /// Set running state
    pub async fn set_running(&self, running: bool) {
        *self.running.write().await = running;
    }

    /// Get config reference
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Get trades reference
    pub fn trades(&self) -> &Arc<RwLock<Vec<Trade>>> {
        &self.trades
    }

    /// Send an RPC message - stores it in the message log for consumers
    pub async fn send(&self, msg: RPCMessage) {
        info!("RPC message: {:?} - {:?}", msg.msg_type.to_string(), msg.data.get("message"));
        let mut log = self.message_log.write().await;
        if log.len() >= 1000 {
            log.drain(..100);
        }
        log.push(msg);
    }

    /// Get recent messages
    pub async fn recent_messages(&self, limit: usize) -> Vec<RPCMessage> {
        let log = self.message_log.read().await;
        log.iter().rev().take(limit).cloned().collect()
    }
}
