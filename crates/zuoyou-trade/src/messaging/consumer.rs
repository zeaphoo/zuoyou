/// External message consumer system
/// Consumes messages from external systems (Kafka, RabbitMQ, Redis, etc.)
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, debug, warn, error};

/// Message source types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageSource {
    /// Apache Kafka
    Kafka {
        brokers: Vec<String>,
        topic: String,
        group_id: String,
    },
    /// RabbitMQ
    RabbitMQ {
        url: String,
        exchange: String,
        queue: String,
        routing_key: String,
    },
    /// Redis Streams
    Redis {
        url: String,
        stream: String,
        consumer_group: String,
    },
    /// MQTT
    MQTT {
        broker: String,
        topic: String,
        client_id: String,
    },
    /// HTTP Webhook
    Webhook {
        url: String,
        secret: Option<String>,
    },
    /// WebSocket
    WebSocket {
        url: String,
        protocols: Vec<String>,
    },
}

/// External message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalMessage {
    /// Message ID
    pub id: String,
    /// Source
    pub source: String,
    /// Message type
    pub message_type: String,
    /// Payload
    pub payload: serde_json::Value,
    /// Timestamp
    pub timestamp: i64,
    /// Metadata
    pub metadata: HashMap<String, String>,
}

/// Message handler trait
#[async_trait::async_trait]
pub trait MessageHandler: Send + Sync {
    /// Handle incoming message
    async fn handle(&self, message: &ExternalMessage) -> Result<(), String>;

    /// Get handler name
    fn name(&self) -> &str;
}

/// Message consumer configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsumerConfig {
    /// Message source
    pub source: MessageSource,
    /// Auto acknowledge
    #[serde(default = "default_true")]
    pub auto_ack: bool,
    /// Maximum retries
    #[serde(default = "default_max_retries")]
    pub max_retries: usize,
    /// Retry delay (seconds)
    #[serde(default = "default_retry_delay")]
    pub retry_delay_secs: u64,
    /// Batch size
    #[serde(default = "default_batch_size")]
    pub batch_size: usize,
    /// Poll interval (milliseconds)
    #[serde(default = "default_poll_interval")]
    pub poll_interval_ms: u64,
    /// Enable consumer
    #[serde(default)]
    pub enabled: bool,
}

fn default_true() -> bool { true }
fn default_max_retries() -> usize { 3 }
fn default_retry_delay() -> u64 { 5 }
fn default_batch_size() -> usize { 10 }
fn default_poll_interval() -> u64 { 100 }

/// Message consumer
pub struct MessageConsumer {
    config: ConsumerConfig,
    handlers: Vec<Arc<dyn MessageHandler>>,
    running: Arc<Mutex<bool>>,
    processed_count: Arc<Mutex<usize>>,
    error_count: Arc<Mutex<usize>>,
}

impl MessageConsumer {
    /// Create new message consumer
    pub fn new(config: ConsumerConfig) -> Self {
        Self {
            config,
            handlers: Vec::new(),
            running: Arc::new(Mutex::new(false)),
            processed_count: Arc::new(Mutex::new(0)),
            error_count: Arc::new(Mutex::new(0)),
        }
    }

    /// Register message handler
    pub fn register_handler(&mut self, handler: Arc<dyn MessageHandler>) {
        info!("Registered message handler: {}", handler.name());
        self.handlers.push(handler);
    }

    /// Start consuming messages
    pub async fn start(&self) -> Result<(), String> {
        if !self.config.enabled {
            warn!("Consumer is disabled");
            return Ok(());
        }

        let mut running = self.running.lock().await;
        if *running {
            warn!("Consumer is already running");
            return Ok(());
        }

        *running = true;
        drop(running);

        info!("Starting message consumer: {:?}", self.config.source);

        // Start polling loop
        let config = self.config.clone();
        let handlers = self.handlers.clone();
        let running = Arc::clone(&self.running);
        let processed_count = Arc::clone(&self.processed_count);
        let error_count = Arc::clone(&self.error_count);

        tokio::spawn(async move {
            Self::poll_loop(
                config,
                handlers,
                running,
                processed_count,
                error_count,
            ).await;
        });

        Ok(())
    }

    /// Stop consuming messages
    pub async fn stop(&self) {
        let mut running = self.running.lock().await;
        *running = false;
        info!("Message consumer stopped");
    }

    /// Polling loop
    async fn poll_loop(
        config: ConsumerConfig,
        handlers: Vec<Arc<dyn MessageHandler>>,
        running: Arc<Mutex<bool>>,
        processed_count: Arc<Mutex<usize>>,
        error_count: Arc<Mutex<usize>>,
    ) {
        info!("Message consumer polling loop started");

        loop {
            // Check if still running
            {
                let is_running = running.lock().await;
                if !*is_running {
                    break;
                }
            }

            // Poll for messages (placeholder - actual implementation depends on source)
            match Self::poll_messages(&config).await {
                Ok(messages) => {
                    for message in messages {
                        // Process message through all handlers
                        for handler in &handlers {
                            if let Err(e) = Self::process_message_with_retry(
                                &message,
                                handler,
                                &config,
                            ).await {
                                error!("Handler {} failed: {}", handler.name(), e);
                                let mut count = error_count.lock().await;
                                *count += 1;
                            }
                        }

                        let mut count = processed_count.lock().await;
                        *count += 1;
                    }
                }
                Err(e) => {
                    error!("Failed to poll messages: {}", e);
                }
            }

            // Wait for next poll
            tokio::time::sleep(
                std::time::Duration::from_millis(config.poll_interval_ms)
            ).await;
        }

        info!("Message consumer polling loop stopped");
    }

    /// Poll messages from source
    async fn poll_messages(config: &ConsumerConfig) -> Result<Vec<ExternalMessage>, String> {
        // This is a placeholder - actual implementation depends on message source
        // In production, implement specific polling for each source type

        match &config.source {
            MessageSource::Kafka { brokers, topic, group_id } => {
                // Kafka consumer requires rdkafka crate - stub for now
                debug!("Polling Kafka: brokers={:?}, topic={}, group={}",
                       brokers, topic, group_id);
                Ok(Vec::new())
            }
            MessageSource::RabbitMQ { url, exchange, queue, routing_key: _ } => {
                // RabbitMQ consumer requires lapin crate - stub for now
                debug!("Polling RabbitMQ: url={}, exchange={}, queue={}",
                       url, exchange, queue);
                Ok(Vec::new())
            }
            MessageSource::Redis { url, stream, consumer_group } => {
                // Redis Streams consumer requires redis crate - stub for now
                debug!("Polling Redis: url={}, stream={}, group={}",
                       url, stream, consumer_group);
                Ok(Vec::new())
            }
            MessageSource::MQTT { broker, topic, client_id } => {
                // MQTT consumer requires rumqttc crate - stub for now
                debug!("Polling MQTT: broker={}, topic={}, client={}",
                       broker, topic, client_id);
                Ok(Vec::new())
            }
            MessageSource::Webhook { url, secret: _ } => {
                // Webhook doesn't poll, it receives push notifications
                debug!("Webhook consumer (push-based): url={}", url);
                Ok(Vec::new())
            }
            MessageSource::WebSocket { url, protocols: _ } => {
                // WebSocket consumer requires async-tungstenite - stub for now
                debug!("Polling WebSocket: url={}", url);
                Ok(Vec::new())
            }
        }
    }

    /// Process message with retry
    async fn process_message_with_retry(
        message: &ExternalMessage,
        handler: &Arc<dyn MessageHandler>,
        config: &ConsumerConfig,
    ) -> Result<(), String> {
        let mut last_error = String::new();

        for attempt in 0..=config.max_retries {
            if attempt > 0 {
                debug!(
                    "Retrying message processing (attempt {}/{}): {}",
                    attempt, config.max_retries, message.id
                );
                tokio::time::sleep(
                    std::time::Duration::from_secs(config.retry_delay_secs)
                ).await;
            }

            match handler.handle(message).await {
                Ok(_) => {
                    if attempt > 0 {
                        debug!("Message {} succeeded after {} retries", message.id, attempt);
                    }
                    return Ok(());
                }
                Err(e) => {
                    last_error = e;
                    warn!(
                        "Failed to process message {} (attempt {}): {}",
                        message.id, attempt + 1, last_error
                    );
                }
            }
        }

        Err(format!(
            "Failed to process message {} after {} attempts: {}",
            message.id, config.max_retries + 1, last_error
        ))
    }

    /// Get processed count
    pub async fn get_processed_count(&self) -> usize {
        *self.processed_count.lock().await
    }

    /// Get error count
    pub async fn get_error_count(&self) -> usize {
        *self.error_count.lock().await
    }

    /// Get consumer stats
    pub async fn get_stats(&self) -> ConsumerStats {
        ConsumerStats {
            processed_count: self.get_processed_count().await,
            error_count: self.get_error_count().await,
            handler_count: self.handlers.len(),
            is_running: *self.running.lock().await,
        }
    }
}

/// Consumer statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsumerStats {
    pub processed_count: usize,
    pub error_count: usize,
    pub handler_count: usize,
    pub is_running: bool,
}

/// Message consumer manager
pub struct ConsumerManager {
    consumers: HashMap<String, Arc<MessageConsumer>>,
}

impl ConsumerManager {
    /// Create new consumer manager
    pub fn new() -> Self {
        Self {
            consumers: HashMap::new(),
        }
    }

    /// Register a consumer
    pub fn register_consumer(&mut self, name: &str, consumer: MessageConsumer) {
        info!("Registered consumer: {}", name);
        self.consumers.insert(name.to_string(), Arc::new(consumer));
    }

    /// Start all consumers
    pub async fn start_all(&self) -> Result<(), String> {
        info!("Starting all message consumers");

        for (name, consumer) in &self.consumers {
            if let Err(e) = consumer.start().await {
                error!("Failed to start consumer {}: {}", name, e);
            }
        }

        Ok(())
    }

    /// Stop all consumers
    pub async fn stop_all(&self) {
        info!("Stopping all message consumers");

        for (name, consumer) in &self.consumers {
            consumer.stop().await;
            debug!("Stopped consumer: {}", name);
        }
    }

    /// Get consumer by name
    pub fn get_consumer(&self, name: &str) -> Option<&Arc<MessageConsumer>> {
        self.consumers.get(name)
    }

    /// Get all consumer stats
    pub async fn get_all_stats(&self) -> HashMap<String, ConsumerStats> {
        let mut stats = HashMap::new();

        for (name, consumer) in &self.consumers {
            stats.insert(name.clone(), consumer.get_stats().await);
        }

        stats
    }

    /// Print consumer stats
    pub async fn print_stats(&self) {
        println!("\n{}", "=".repeat(80));
        println!("{:^80}", "MESSAGE CONSUMER STATS");
        println!("{}\n", "=".repeat(80));

        let stats = self.get_all_stats().await;

        for (name, stat) in stats {
            println!("Consumer: {}", name);
            println!("  Status:         {}", if stat.is_running { "Running" } else { "Stopped" });
            println!("  Processed:      {} messages", stat.processed_count);
            println!("  Errors:         {}", stat.error_count);
            println!("  Handlers:       {}", stat.handler_count);

            if stat.processed_count > 0 && stat.error_count > 0 {
                let error_rate = (stat.error_count as f64 / stat.processed_count as f64) * 100.0;
                println!("  Error Rate:     {:.2}%", error_rate);
            }
            println!();
        }

        println!("{}", "=".repeat(80));
    }
}

impl Default for ConsumerManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Example message handler for trading signals
pub struct TradingSignalHandler;

#[async_trait::async_trait]
impl MessageHandler for TradingSignalHandler {
    async fn handle(&self, message: &ExternalMessage) -> Result<(), String> {
        debug!("Processing trading signal: {:?}", message);

        // Extract signal from message
        let signal = message.payload.get("signal")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'signal' field")?;

        let pair = message.payload.get("pair")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'pair' field")?;

        info!("Received trading signal: {} for {}", signal, pair);
        // Process signal - would integrate with OrderExecutor
        debug!("Trading signal {} dispatched for {}", signal, pair);
        Ok(())
    }

    fn name(&self) -> &str {
        "TradingSignalHandler"
    }
}

/// Example message handler for market data
pub struct MarketDataHandler;

#[async_trait::async_trait]
impl MessageHandler for MarketDataHandler {
    async fn handle(&self, message: &ExternalMessage) -> Result<(), String> {
        debug!("Processing market data: {:?}", message);

        // Extract market data
        let data_type = message.payload.get("type")
            .and_then(|v| v.as_str())
            .ok_or("Missing 'type' field")?;

        info!("Received market data: {}", data_type);
        // Update market data cache with OHLCV, orderbook, etc.
        debug!("Market data {} cached", data_type);
        Ok(())
    }

    fn name(&self) -> &str {
        "MarketDataHandler"
    }
}
