/// Message Queue System - handles async message processing
/// Mirrors freqtrade's MessageQueue system for notifications and events
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, warn, error};
use chrono::{DateTime, Utc};

/// Message types for different notifications and events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageType {
    /// Trade entry notification
    Entry,
    /// Trade exit notification
    Exit,
    /// Stoploss triggered
    Stoploss,
    /// Order filled
    OrderFilled,
    /// Order cancelled
    OrderCancelled,
    /// Strategy signal
    StrategySignal,
    /// Error notification
    Error,
    /// Warning notification
    Warning,
    /// Custom message
    Custom(String),
}

/// Priority levels for message processing
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MessagePriority {
    Low = 0,
    Normal = 1,
    High = 2,
    Critical = 3,
}

/// Message structure for queue processing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub message_type: MessageType,
    pub priority: MessagePriority,
    pub title: String,
    pub body: String,
    pub data: Option<serde_json::Value>,
    pub timestamp: DateTime<Utc>,
    pub processed: bool,
}

impl Message {
    /// Create a new message
    pub fn new(
        message_type: MessageType,
        priority: MessagePriority,
        title: String,
        body: String,
        data: Option<serde_json::Value>,
    ) -> Self {
        Self {
            id: format!("msg_{}_{}", Utc::now().timestamp_millis(), rand::random::<u32>()),
            message_type,
            priority,
            title,
            body,
            data,
            timestamp: Utc::now(),
            processed: false,
        }
    }

    /// Create an entry notification message
    pub fn entry(pair: &str, amount: f64, price: f64, tag: Option<&str>) -> Self {
        let tag_str = tag.unwrap_or("N/A");
        Self::new(
            MessageType::Entry,
            MessagePriority::High,
            "Trade Entry".to_string(),
            format!("Opened {} position: {} @ {:.8} (tag: {})", pair, amount, price, tag_str),
            Some(serde_json::json!({
                "pair": pair,
                "amount": amount,
                "price": price,
                "tag": tag_str
            })),
        )
    }

    /// Create an exit notification message
    pub fn exit(pair: &str, amount: f64, price: f64, profit: f64, reason: &str) -> Self {
        Self::new(
            MessageType::Exit,
            MessagePriority::High,
            "Trade Exit".to_string(),
            format!(
                "Closed {} position: {} @ {:.8} | Profit: {:.2}% | Reason: {}",
                pair, amount, price, profit * 100.0, reason
            ),
            Some(serde_json::json!({
                "pair": pair,
                "amount": amount,
                "price": price,
                "profit": profit,
                "reason": reason
            })),
        )
    }

    /// Create a stoploss notification message
    pub fn stoploss(pair: &str, price: f64, current_profit: f64) -> Self {
        Self::new(
            MessageType::Stoploss,
            MessagePriority::Critical,
            "Stoploss Triggered".to_string(),
            format!("Stoploss hit for {} @ {:.8} | Profit: {:.2}%", pair, price, current_profit * 100.0),
            Some(serde_json::json!({
                "pair": pair,
                "price": price,
                "profit": current_profit
            })),
        )
    }

    /// Create an order filled message
    pub fn order_filled(pair: &str, order_type: &str, amount: f64, price: f64) -> Self {
        Self::new(
            MessageType::OrderFilled,
            MessagePriority::Normal,
            "Order Filled".to_string(),
            format!("{} order filled: {} @ {:.8}", order_type, amount, price),
            Some(serde_json::json!({
                "pair": pair,
                "order_type": order_type,
                "amount": amount,
                "price": price
            })),
        )
    }

    /// Create an error message
    pub fn error(context: &str, error_msg: &str) -> Self {
        Self::new(
            MessageType::Error,
            MessagePriority::Critical,
            "Error".to_string(),
            format!("{}: {}", context, error_msg),
            Some(serde_json::json!({
                "context": context,
                "error": error_msg
            })),
        )
    }
}

/// Message queue for async processing
pub struct MessageQueue {
    queue: Arc<Mutex<VecDeque<Message>>>,
    max_size: usize,
}

impl MessageQueue {
    /// Create a new message queue
    pub fn new(max_size: usize) -> Self {
        Self {
            queue: Arc::new(Mutex::new(VecDeque::with_capacity(max_size))),
            max_size,
        }
    }

    /// Add a message to the queue
    pub async fn enqueue(&self, message: Message) -> Result<(), String> {
        let mut queue = self.queue.lock().await;
        
        if queue.len() >= self.max_size {
            // Remove oldest message if queue is full
            queue.pop_front();
            warn!("Message queue full, removing oldest message");
        }
        
        queue.push_back(message);
        Ok(())
    }

    /// Process next message from queue (FIFO with priority)
    pub async fn dequeue(&self) -> Option<Message> {
        let mut queue = self.queue.lock().await;
        
        if queue.is_empty() {
            return None;
        }

        // Find highest priority unprocessed message
        let mut best_idx = 0;
        let mut best_priority = MessagePriority::Low;
        
        for (i, msg) in queue.iter().enumerate() {
            if !msg.processed && msg.priority > best_priority {
                best_idx = i;
                best_priority = msg.priority.clone();
            }
        }

        // Remove and return the message
        let mut message = queue.remove(best_idx).unwrap();
        message.processed = true;
        Some(message)
    }

    /// Get queue length
    pub async fn len(&self) -> usize {
        let queue = self.queue.lock().await;
        queue.len()
    }

    /// Check if queue is empty
    pub async fn is_empty(&self) -> bool {
        let queue = self.queue.lock().await;
        queue.is_empty()
    }

    /// Clear all messages
    pub async fn clear(&self) {
        let mut queue = self.queue.lock().await;
        queue.clear();
        info!("Message queue cleared");
    }

    /// Get queue stats
    pub async fn stats(&self) -> MessageQueueStats {
        let queue = self.queue.lock().await;
        let total = queue.len();
        let processed = queue.iter().filter(|m| m.processed).count();
        let pending = total - processed;
        
        MessageQueueStats {
            total,
            processed,
            pending,
            by_type: self.count_by_type(&queue),
        }
    }

    /// Count messages by type
    fn count_by_type(&self, queue: &VecDeque<Message>) -> serde_json::Value {
        let mut counts = std::collections::HashMap::new();
        for msg in queue.iter() {
            let type_name = match &msg.message_type {
                MessageType::Entry => "entry",
                MessageType::Exit => "exit",
                MessageType::Stoploss => "stoploss",
                MessageType::OrderFilled => "order_filled",
                MessageType::OrderCancelled => "order_cancelled",
                MessageType::StrategySignal => "strategy_signal",
                MessageType::Error => "error",
                MessageType::Warning => "warning",
                MessageType::Custom(_) => "custom",
            };
            
            let count = counts.entry(type_name.to_string()).or_insert(0i64);
            *count += 1;
        }
        serde_json::to_value(counts).unwrap_or(serde_json::json!({}))
    }
}

/// Message queue statistics
#[derive(Debug, Serialize)]
pub struct MessageQueueStats {
    pub total: usize,
    pub processed: usize,
    pub pending: usize,
    pub by_type: serde_json::Value,
}

/// Message handler trait - implement to process messages
#[async_trait::async_trait]
pub trait MessageHandler: Send + Sync {
    /// Handle a message
    async fn handle_message(&self, message: &Message) -> Result<(), String>;
}

/// Message processor - processes messages with handlers
pub struct MessageProcessor {
    queue: Arc<MessageQueue>,
    handlers: Vec<Box<dyn MessageHandler>>,
    running: Arc<Mutex<bool>>,
}

impl MessageProcessor {
    /// Create a new message processor
    pub fn new(queue: Arc<MessageQueue>) -> Self {
        Self {
            queue,
            handlers: Vec::new(),
            running: Arc::new(Mutex::new(false)),
        }
    }

    /// Add a message handler
    pub fn add_handler(&mut self, handler: Box<dyn MessageHandler>) {
        self.handlers.push(handler);
    }

    /// Start processing messages in background
    pub async fn start(&self) {
        let mut running = self.running.lock().await;
        if *running {
            warn!("Message processor already running");
            return;
        }
        *running = true;
        drop(running);

        info!("Message processor started");
        
        // Process messages
        while *self.running.lock().await {
            if let Some(message) = self.queue.dequeue().await {
                self.process_message(&message).await;
            } else {
                // No messages, wait a bit
                tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
            }
        }
        
        info!("Message processor stopped");
    }

    /// Stop processing messages
    pub async fn stop(&self) {
        let mut running = self.running.lock().await;
        *running = false;
        info!("Message processor stopping...");
    }

    /// Process a single message through all handlers
    async fn process_message(&self, message: &Message) {
        info!(
            "Processing message: {} - {} [priority: {:?}]",
            message.id, message.title, message.priority
        );

        for handler in &self.handlers {
            if let Err(e) = handler.handle_message(message).await {
                error!("Handler error processing message {}: {}", message.id, e);
            }
        }
    }

    /// Get queue stats
    pub async fn queue_stats(&self) -> MessageQueueStats {
        self.queue.stats().await
    }
}

/// Simple console message handler for testing
pub struct ConsoleMessageHandler;

#[async_trait::async_trait]
impl MessageHandler for ConsoleMessageHandler {
    async fn handle_message(&self, message: &Message) -> Result<(), String> {
        match message.priority {
            MessagePriority::Critical => {
                error!("[{}] {}", message.title, message.body);
            }
            MessagePriority::High => {
                info!("[{}] {}", message.title, message.body);
            }
            _ => {
                info!("[{}] {}", message.title, message.body);
            }
        }
        Ok(())
    }
}
