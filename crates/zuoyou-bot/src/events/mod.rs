use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Serialize, Deserialize};
use tracing::{info, debug};

/// Event types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EventType {
    TradeOpened,
    TradeClosed,
    OrderFilled,
    OrderCancelled,
    EntrySignal,
    ExitSignal,
    StoplossHit,
    RoiReached,
    ProtectionTriggered,
    BalanceUpdate,
    StrategyReload,
    BotStarted,
    BotStopped,
    Custom(String),
}

impl std::fmt::Display for EventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EventType::TradeOpened => write!(f, "trade_opened"),
            EventType::TradeClosed => write!(f, "trade_closed"),
            EventType::OrderFilled => write!(f, "order_filled"),
            EventType::OrderCancelled => write!(f, "order_cancelled"),
            EventType::EntrySignal => write!(f, "entry_signal"),
            EventType::ExitSignal => write!(f, "exit_signal"),
            EventType::StoplossHit => write!(f, "stoploss_hit"),
            EventType::RoiReached => write!(f, "roi_reached"),
            EventType::ProtectionTriggered => write!(f, "protection_triggered"),
            EventType::BalanceUpdate => write!(f, "balance_update"),
            EventType::StrategyReload => write!(f, "strategy_reload"),
            EventType::BotStarted => write!(f, "bot_started"),
            EventType::BotStopped => write!(f, "bot_stopped"),
            EventType::Custom(s) => write!(f, "custom:{}", s),
        }
    }
}

/// Event data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub event_type: EventType,
    pub timestamp: i64,
    pub data: serde_json::Value,
    pub source: String,
}

impl Event {
    pub fn new(event_type: EventType, data: serde_json::Value, source: &str) -> Self {
        Self {
            event_type,
            timestamp: chrono::Utc::now().timestamp_millis(),
            data,
            source: source.to_string(),
        }
    }
}

/// Event handler trait
#[async_trait::async_trait]
pub trait EventHandler: Send + Sync {
    /// Handle event
    async fn handle(&self, event: &Event);
    
    /// Get handler name
    fn name(&self) -> &str;
}

/// Event manager
pub struct EventManager {
    handlers: Arc<RwLock<HashMap<EventType, Vec<Box<dyn EventHandler>>>>>,
    event_history: Arc<RwLock<Vec<Event>>>,
    max_history: usize,
}

impl EventManager {
    pub fn new(max_history: usize) -> Self {
        Self {
            handlers: Arc::new(RwLock::new(HashMap::new())),
            event_history: Arc::new(RwLock::new(Vec::new())),
            max_history,
        }
    }
    
    /// Register event handler
    pub async fn register_handler(
        &self,
        event_type: EventType,
        handler: Box<dyn EventHandler>,
    ) {
        let mut handlers = self.handlers.write().await;
        let handlers_vec = handlers.entry(event_type.clone()).or_insert_with(Vec::new);
        handlers_vec.push(handler);
        
        debug!("Registered handler for event: {}", event_type);
    }
    
    /// Emit event
    pub async fn emit(&self, event: Event) {
        debug!("Emitting event: {}", event.event_type);
        
        // Store in history
        {
            let mut history = self.event_history.write().await;
            history.push(event.clone());
            
            // Trim history
            if history.len() > self.max_history {
                let remove_count = history.len() - self.max_history;
                history.drain(0..remove_count);
            }
        }
        
        // Notify handlers
        let handlers = self.handlers.read().await;
        if let Some(handlers_for_event) = handlers.get(&event.event_type) {
            for handler in handlers_for_event {
                handler.handle(&event).await;
            }
        }
        
        // Also notify "all events" handlers if registered
        if let Some(all_handlers) = handlers.get(&EventType::Custom("*".to_string())) {
            for handler in all_handlers {
                handler.handle(&event).await;
            }
        }
    }
    
    /// Get event history
    pub async fn get_history(&self, limit: Option<usize>) -> Vec<Event> {
        let history = self.event_history.read().await;
        let limit = limit.unwrap_or(history.len());
        history.iter().rev().take(limit).cloned().collect()
    }
    
    /// Get events by type
    pub async fn get_events_by_type(&self, event_type: &EventType, limit: usize) -> Vec<Event> {
        let history = self.event_history.read().await;
        history.iter()
            .filter(|e| &e.event_type == event_type)
            .rev()
            .take(limit)
            .cloned()
            .collect()
    }
    
    /// Clear history
    pub async fn clear_history(&self) {
        let mut history = self.event_history.write().await;
        history.clear();
        info!("Event history cleared");
    }
}

/// Logging event handler
pub struct LoggingEventHandler;

#[async_trait::async_trait]
impl EventHandler for LoggingEventHandler {
    async fn handle(&self, event: &Event) {
        info!("📢 Event: {} | Source: {} | Data: {}", 
            event.event_type, 
            event.source, 
            serde_json::to_string(&event.data).unwrap_or_default());
    }
    
    fn name(&self) -> &str {
        "LoggingEventHandler"
    }
}

/// Metrics event handler
pub struct MetricsEventHandler {
    pub event_counts: Arc<RwLock<HashMap<String, usize>>>,
}

#[async_trait::async_trait]
impl EventHandler for MetricsEventHandler {
    async fn handle(&self, event: &Event) {
        let mut counts = self.event_counts.write().await;
        let event_name = event.event_type.to_string();
        *counts.entry(event_name).or_insert(0) += 1;
    }
    
    fn name(&self) -> &str {
        "MetricsEventHandler"
    }
}

impl Default for MetricsEventHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl MetricsEventHandler {
    pub fn new() -> Self {
        Self {
            event_counts: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    pub async fn get_counts(&self) -> HashMap<String, usize> {
        self.event_counts.read().await.clone()
    }
}
