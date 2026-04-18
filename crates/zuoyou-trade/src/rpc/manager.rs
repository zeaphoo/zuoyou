use crate::config::Config;
use crate::errors::Result;
use crate::rpc::RPC;
use crate::persistence::models::Trade;
use std::sync::Arc;
use tokio::sync::RwLock;

/// RPC Manager
pub struct RPCManager {
    rpc: RPC,
}

impl RPCManager {
    pub fn new(
        config: Config,
        trades: Arc<RwLock<Vec<Trade>>>,
        running: Arc<RwLock<bool>>,
    ) -> Result<Self> {
        let rpc = RPC::new(config, trades, running);
        Ok(Self { rpc })
    }
    
    /// Get RPC instance
    pub fn rpc(&self) -> &RPC {
        &self.rpc
    }
}
