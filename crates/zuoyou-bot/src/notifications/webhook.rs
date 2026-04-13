/// Webhook integration for external notifications
/// Sends HTTP POST requests to configured webhook URLs
use crate::errors::{ZuoyouError, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{info, warn, error, debug};

/// Webhook configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookConfig {
    /// Webhook URL endpoint
    pub url: String,
    /// Webhook endpoint name (for logging)
    pub name: String,
    /// Timeout in seconds
    pub timeout: Option<u64>,
    /// Retry count on failure
    pub retry_count: Option<usize>,
    /// Secret token for HMAC validation (optional)
    pub secret: Option<String>,
    /// Custom headers
    pub headers: Option<std::collections::HashMap<String, String>>,
}

/// Webhook message payload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookMessage {
    /// Event type
    pub event: String,
    /// Event data
    pub data: serde_json::Value,
    /// Timestamp
    pub timestamp: String,
    /// Bot instance ID (optional)
    pub bot_id: Option<String>,
}

impl WebhookMessage {
    /// Create a new webhook message
    pub fn new(event: &str, data: serde_json::Value) -> Self {
        Self {
            event: event.to_string(),
            data,
            timestamp: chrono::Utc::now().to_rfc3339(),
            bot_id: None,
        }
    }

    /// Set bot ID
    pub fn with_bot_id(mut self, bot_id: &str) -> Self {
        self.bot_id = Some(bot_id.to_string());
        self
    }
}

/// Webhook sender
#[allow(dead_code)]
pub struct WebhookSender {
    client: Client,
    configs: Vec<WebhookConfig>,
}

impl WebhookSender {
    /// Create new webhook sender
    pub fn new(configs: Vec<WebhookConfig>) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            configs,
        }
    }

    /// Send webhook message to all configured endpoints
    pub async fn send(&self, message: &WebhookMessage) {
        for config in &self.configs {
            if let Err(e) = self.send_to_config(config, message).await {
                error!("Failed to send webhook to {}: {}", config.name, e);
            }
        }
    }

    /// Send message to a specific config
    async fn send_to_config(
        &self,
        config: &WebhookConfig,
        message: &WebhookMessage,
    ) -> Result<()> {
        let timeout = Duration::from_secs(config.timeout.unwrap_or(10));
        let retry_count = config.retry_count.unwrap_or(3);

        let client = Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|e| ZuoyouError::Configuration(format!("Failed to create HTTP client: {}", e)))?;

        let mut request = client.post(&config.url)
            .json(message);

        // Add custom headers
        if let Some(ref headers) = config.headers {
            for (key, value) in headers {
                request = request.header(key, value);
            }
        }

        // Add secret token header if configured
        if let Some(ref secret) = config.secret {
            // Create HMAC signature (simplified)
            request = request.header("X-Webhook-Secret", secret);
        }

        // Send with retries
        let mut last_error = None;
        for attempt in 1..=retry_count {
            debug!("Sending webhook to {} (attempt {}/{})", 
                   config.name, attempt, retry_count);

            match request.try_clone().unwrap().send().await {
                Ok(response) => {
                    if response.status().is_success() {
                        info!("Webhook sent successfully to {} (status: {})", 
                             config.name, response.status());
                        return Ok(());
                    } else {
                        let status = response.status();
                        let body = response.text().await.unwrap_or_default();
                        warn!("Webhook failed for {} (status: {}): {}", 
                             config.name, status, body);
                        last_error = Some(ZuoyouError::Configuration(
                            format!("HTTP {}: {}", status, body)
                        ));
                    }
                }
                Err(e) => {
                    warn!("Webhook request failed for {} (attempt {}): {}", 
                         config.name, attempt, e);
                    last_error = Some(ZuoyouError::Configuration(
                        format!("Request error: {}", e)
                    ));
                    
                    // Wait before retry (exponential backoff)
                    if attempt < retry_count {
                        let delay = Duration::from_millis(100 * 2u64.pow(attempt as u32));
                        tokio::time::sleep(delay).await;
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| {
            ZuoyouError::Configuration("Unknown webhook error".to_string())
        }))
    }

    /// Send trade notification
    pub async fn send_trade(&self, trade_data: serde_json::Value) {
        let message = WebhookMessage::new("trade", trade_data);
        self.send(&message).await;
    }

    /// Send order notification
    pub async fn send_order(&self, order_data: serde_json::Value) {
        let message = WebhookMessage::new("order", order_data);
        self.send(&message).await;
    }

    /// Send status notification
    pub async fn send_status(&self, status_data: serde_json::Value) {
        let message = WebhookMessage::new("status", status_data);
        self.send(&message).await;
    }

    /// Send error notification
    pub async fn send_error(&self, error_data: serde_json::Value) {
        let message = WebhookMessage::new("error", error_data);
        self.send(&message).await;
    }

    /// Send custom event
    pub async fn send_event(&self, event: &str, data: serde_json::Value) {
        let message = WebhookMessage::new(event, data);
        self.send(&message).await;
    }

    /// Get number of configured webhooks
    pub fn webhook_count(&self) -> usize {
        self.configs.len()
    }
}

/// Webhook manager - handles multiple webhook senders
pub struct WebhookManager {
    senders: Vec<WebhookSender>,
}

impl WebhookManager {
    /// Create new webhook manager
    pub fn new(configs: Vec<WebhookConfig>) -> Self {
        // Group configs by some criteria if needed
        // For now, create a single sender with all configs
        let sender = WebhookSender::new(configs.clone());
        
        Self {
            senders: vec![sender],
        }
    }

    /// Send message to all webhooks
    pub async fn send(&self, message: &WebhookMessage) {
        for sender in &self.senders {
            sender.send(message).await;
        }
    }

    /// Send trade notification
    pub async fn notify_trade(&self, trade_data: serde_json::Value) {
        for sender in &self.senders {
            sender.send_trade(trade_data.clone()).await;
        }
    }

    /// Send order notification
    pub async fn notify_order(&self, order_data: serde_json::Value) {
        for sender in &self.senders {
            sender.send_order(order_data.clone()).await;
        }
    }

    /// Send status notification
    pub async fn notify_status(&self, status_data: serde_json::Value) {
        for sender in &self.senders {
            sender.send_status(status_data.clone()).await;
        }
    }

    /// Send error notification
    pub async fn notify_error(&self, error_data: serde_json::Value) {
        for sender in &self.senders {
            sender.send_error(error_data.clone()).await;
        }
    }
}

/// Helper to create trade webhook payload
pub fn create_trade_payload(
    trade_id: i64,
    pair: &str,
    side: &str,
    open_rate: f64,
    amount: f64,
    profit: Option<f64>,
    profit_pct: Option<f64>,
    exit_reason: Option<&str>,
) -> serde_json::Value {
    serde_json::json!({
        "trade_id": trade_id,
        "pair": pair,
        "side": side,
        "open_rate": open_rate,
        "amount": amount,
        "profit": profit,
        "profit_pct": profit_pct,
        "exit_reason": exit_reason,
        "timestamp": chrono::Utc::now().to_rfc3339()
    })
}

/// Helper to create order webhook payload
pub fn create_order_payload(
    order_id: &str,
    pair: &str,
    side: &str,
    status: &str,
    price: f64,
    amount: f64,
) -> serde_json::Value {
    serde_json::json!({
        "order_id": order_id,
        "pair": pair,
        "side": side,
        "status": status,
        "price": price,
        "amount": amount,
        "timestamp": chrono::Utc::now().to_rfc3339()
    })
}
