use crate::config::Config;
use crate::errors::Result;
use crate::rpc::types::*;
use crate::persistence::models::Trade;
use rust_decimal::Decimal;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

/// RPC implementation
pub struct RPC {
    config: Config,
    trades: Arc<RwLock<Vec<Trade>>>,
    running: Arc<RwLock<bool>>,
}

impl RPC {
    pub fn new(config: Config, trades: Arc<RwLock<Vec<Trade>>>, running: Arc<RwLock<bool>>) -> Self {
        Self {
            config,
            trades,
            running,
        }
    }
    
    /// Start bot
    pub async fn rpc_start(&self) -> Result<String> {
        let mut running = self.running.write().await;
        *running = true;
        info!("Bot started via RPC");
        Ok("Bot started".to_string())
    }
    
    /// Stop bot
    pub async fn rpc_stop(&self) -> Result<String> {
        let mut running = self.running.write().await;
        *running = false;
        info!("Bot stopped via RPC");
        Ok("Bot stopped".to_string())
    }
    
    /// Get bot status
    pub async fn rpc_status(&self) -> Result<StatusResponse> {
        let running = *self.running.read().await;
        
        Ok(StatusResponse {
            state: if running { "running".to_string() } else { "stopped".to_string() },
            running,
            strategy: self.config.strategy.clone(),
            strategy_version: "1.0.0".to_string(),
        })
    }
    
    /// Get trade status
    pub async fn rpc_trade_status(&self) -> Result<Vec<TradeResponse>> {
        let trades = self.trades.read().await;
        let mut result = Vec::new();
        
        for trade in trades.iter() {
            let parts: Vec<&str> = trade.pair.split('/').collect();
            let base = parts.first().unwrap_or(&"").to_string();
            let quote = parts.get(1).unwrap_or(&"").to_string();
            
            result.push(TradeResponse {
                trade_id: trade.id,
                pair: trade.pair.clone(),
                base_currency: base,
                quote_currency: quote,
                is_open: trade.is_open,
                open_rate: trade.open_rate,
                close_rate: trade.close_rate,
                amount: trade.amount.unwrap_or(Decimal::ZERO),
                stake_amount: trade.stake_amount,
                profit_ratio: trade.profit_ratio,
                profit_abs: trade.close_profit_abs,
                open_timestamp: trade.open_timestamp.timestamp_millis(),
                close_timestamp: trade.close_timestamp.map(|t| t.timestamp_millis()),
            });
        }
        
        Ok(result)
    }
    
    /// Get profit statistics
    pub async fn rpc_profit(&self) -> Result<ProfitResponse> {
        let trades = self.trades.read().await;
        
        let closed_trades: Vec<&Trade> = trades.iter()
            .filter(|t| !t.is_open)
            .collect();
        
        let total_profit: Decimal = closed_trades.iter()
            .map(|t| t.close_profit_abs.unwrap_or(Decimal::ZERO))
            .sum();
        
        let trade_count = trades.len();
        let closed_count = closed_trades.len();
        
        Ok(ProfitResponse {
            profit_closed_coin: total_profit,
            profit_closed_percent: if trade_count > 0 {
                total_profit / Decimal::from(trade_count) / Decimal::from(100)
            } else {
                Decimal::ZERO
            },
            profit_all_coin: total_profit,
            profit_all_percent: Decimal::ZERO,
            trade_count,
            closed_trade_count: closed_count,
            first_trade_timestamp: trades.first().map(|t| t.open_timestamp.timestamp_millis()),
            latest_trade_timestamp: trades.last().map(|t| t.open_timestamp.timestamp_millis()),
            avg_duration: None,
        })
    }
    
    /// Get balance
    pub async fn rpc_balance(&self) -> Result<BalanceResponse> {
        // TODO: Fetch from wallet manager
        Ok(BalanceResponse {
            currencies: vec![],
            total: Decimal::ZERO,
            symbol: "USDT".to_string(),
            value: Decimal::ZERO,
            stake: "USDT".to_string(),
        })
    }
    
    /// Get performance
    pub async fn rpc_performance(&self) -> Result<Vec<PerformanceEntry>> {
        let trades = self.trades.read().await;
        let mut performance_map = std::collections::HashMap::new();
        
        for trade in trades.iter().filter(|t| !t.is_open) {
            let entry = performance_map.entry(trade.pair.clone())
                .or_insert_with(|| PerformanceEntry {
                    pair: trade.pair.clone(),
                    profit: Decimal::ZERO,
                    profit_ratio: Decimal::ZERO,
                    count: 0,
                });
            
            entry.profit += trade.close_profit_abs.unwrap_or(Decimal::ZERO);
            entry.profit_ratio += trade.close_profit.unwrap_or(Decimal::ZERO);
            entry.count += 1;
        }
        
        let mut performance: Vec<PerformanceEntry> = performance_map.into_values().collect();
        performance.sort_by(|a, b| b.profit_ratio.cmp(&a.profit_ratio));
        
        Ok(performance)
    }
    
    /// Get daily profit
    pub async fn rpc_daily(&self, _days: usize) -> Result<Vec<DailyProfit>> {
        // TODO: Implement daily profit calculation
        Ok(vec![])
    }
    
    /// Get count
    pub async fn rpc_count(&self) -> Result<CountResponse> {
        let trades = self.trades.read().await;
        let current = trades.iter().filter(|t| t.is_open).count();
        
        let total_stake: Decimal = trades.iter()
            .filter(|t| t.is_open)
            .map(|t| t.stake_amount)
            .sum();
        
        Ok(CountResponse {
            current,
            max: self.config.max_open_trades as usize,
            total_stake,
        })
    }
    
    /// Get whitelist
    pub fn rpc_whitelist(&self) -> Result<Vec<String>> {
        Ok(self.config.whitelist.clone())
    }
    
    /// Get blacklist
    pub fn rpc_blacklist(&self) -> Result<Vec<String>> {
        Ok(vec![])
    }
    
    /// Get logs
    pub fn rpc_logs(&self, _limit: usize) -> Result<Vec<serde_json::Value>> {
        // TODO: Implement log retrieval
        Ok(vec![])
    }
    
    /// Get version
    pub fn rpc_version(&self) -> Result<serde_json::Value> {
        Ok(serde_json::json!({
            "version": "1.0.0",
            "api_version": "2.47"
        }))
    }
    
    /// Show config
    pub fn rpc_show_config(&self) -> Result<serde_json::Value> {
        Ok(serde_json::json!({
            "version": "1.0.0",
            "strategy": self.config.strategy,
            "strategy_version": "1.0.0",
            "dry_run": self.config.dry_run,
            "timeframe": self.config.timeframe,
            "timeframe_ms": 300000,
            "stake_currency": "USDT",
            "stake_amount": self.config.stake_amount,
            "max_open_trades": self.config.max_open_trades as usize,
            "minimal_roi": {},
            "stoploss": null,
        }))
    }
}
