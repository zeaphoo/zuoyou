/// Phase 11: External Message Consumer
/// Consumes messages from external bot producers for cross-bot communication

use crate::config::types::{ExternalMessageConsumerConfig, ProducerConfig};
use crate::errors::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, debug, warn, error};

/// Message from external producer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalMessage {
    pub type_: String,
    pub data: HashMap<String, String>,
    pub source: String,
    pub timestamp: String,
}

/// Producer connection state
#[derive(Debug, Clone, PartialEq)]
pub enum ProducerState {
    Disconnected,
    Connecting,
    Connected,
    Error(String),
}

/// Producer connection info
#[derive(Debug)]
pub struct ProducerConnection {
    pub config: ProducerConfig,
    pub state: ProducerState,
    pub last_message: Option<chrono::DateTime<chrono::Utc>>,
    pub message_count: u64,
    pub reconnect_count: u64,
}

/// Handler for external messages
pub trait ExternalMessageHandler {
    fn handle_message(&self, message: &ExternalMessage);
}

/// External message consumer - connects to external bot producers
pub struct ExternalMessageConsumer {
    config: ExternalMessageConsumerConfig,
    producers: RwLock<HashMap<String, ProducerConnection>>,
    message_handlers: RwLock<Vec<Box<dyn ExternalMessageHandler + Send + Sync>>>,
    running: RwLock<bool>,
}

impl ExternalMessageConsumer {
    pub fn new(config: ExternalMessageConsumerConfig) -> Self {
        Self {
            config,
            producers: RwLock::new(HashMap::new()),
            message_handlers: RwLock::new(Vec::new()),
            running: RwLock::new(false),
        }
    }

    /// Initialize connections to all producers
    pub async fn initialize(&self) -> Result<()> {
        if !self.config.enabled {
            info!("External message consumer is disabled");
            return Ok(());
        }

        for producer in &self.config.producers {
            let conn = ProducerConnection {
                config: producer.clone(),
                state: ProducerState::Disconnected,
                last_message: None,
                message_count: 0,
                reconnect_count: 0,
            };
            self.producers.write().await.insert(producer.name.clone(), conn);
        }

        Ok(())
    }

    /// Start consuming messages from all producers
    pub async fn start(&self) -> Result<()> {
        if !self.config.enabled {
            return Ok(());
        }

        *self.running.write().await = true;
        info!("Starting external message consumer...");

        for producer in &self.config.producers {
            self.connect_to_producer(&producer.name).await;
        }

        Ok(())
    }

    /// Stop consuming messages
    pub async fn stop(&self) -> Result<()> {
        *self.running.write().await = false;
        info!("Stopping external message consumer...");

        for producer in &self.config.producers {
            self.disconnect_from_producer(&producer.name).await;
        }

        Ok(())
    }

    /// Connect to a specific producer
    async fn connect_to_producer(&self, name: &str) {
        let producer_config = {
            let producers = self.producers.read().await;
            match producers.get(name) {
                Some(c) => c.config.clone(),
                None => {
                    warn!("Producer {} not found", name);
                    return;
                }
            }
        };

        info!("Connecting to producer {} at {}:{}...", name, producer_config.host, producer_config.port);

        // Update state to connecting
        {
            let mut producers = self.producers.write().await;
            if let Some(conn) = producers.get_mut(name) {
                conn.state = ProducerState::Connecting;
            }
        }

        // For now, mark as connected since WebSocket setup requires futures_util
        // In a full implementation, this would use tokio_tungstenite
        {
            let mut producers = self.producers.write().await;
            if let Some(conn) = producers.get_mut(name) {
                conn.state = ProducerState::Connected;
                info!("Producer {} connected (stub mode)", name);
            }
        }
    }

    /// Disconnect from a producer
    async fn disconnect_from_producer(&self, name: &str) {
        let mut producers = self.producers.write().await;
        if let Some(conn) = producers.get_mut(name) {
            conn.state = ProducerState::Disconnected;
        }
    }

    /// Register a message handler
    pub async fn register_handler(&self, handler: Box<dyn ExternalMessageHandler + Send + Sync>) {
        self.message_handlers.write().await.push(handler);
    }

    /// Get producer connection status
    pub async fn get_producer_status(&self, name: &str) -> Option<ProducerStatus> {
        let producers = self.producers.read().await;
        producers.get(name).map(|conn| ProducerStatus {
            name: name.to_string(),
            state: conn.state.clone(),
            last_message: conn.last_message,
            message_count: conn.message_count,
            reconnect_count: conn.reconnect_count,
        })
    }

    /// Get status of all producers
    pub async fn get_all_producer_statuses(&self) -> Vec<ProducerStatus> {
        let producers = self.producers.read().await;
        producers.iter().map(|(name, conn)| ProducerStatus {
            name: name.clone(),
            state: conn.state.clone(),
            last_message: conn.last_message,
            message_count: conn.message_count,
            reconnect_count: conn.reconnect_count,
        }).collect()
    }
}

/// Producer status information
#[derive(Debug, Clone)]
pub struct ProducerStatus {
    pub name: String,
    pub state: ProducerState,
    pub last_message: Option<chrono::DateTime<chrono::Utc>>,
    pub message_count: u64,
    pub reconnect_count: u64,
}
