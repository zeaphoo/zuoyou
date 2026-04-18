pub mod telegram;
pub mod webhook;
pub mod discord;
pub mod advanced_notifications;

pub use telegram::{TelegramBot, TelegramConfig, TelegramMessage, TelegramSender, BotCommand};
pub use webhook::{WebhookConfig, WebhookMessage, WebhookSender, WebhookManager};
pub use discord::{
    DiscordClient, DiscordConfig, DiscordEmbed, DiscordEmbedField, DiscordEmbedFooter,
    DiscordMessage, DiscordNotificationBuilder, NotificationType
};
pub use advanced_notifications::{
    TelegramCommandHandler,
    CommandHandler,
    BuiltInCommand,
    InlineKeyboardBuilder,
    InlineKeyboardButton,
    NotificationTemplateManager,
    NotificationRateLimiter,
    RateLimit,
    NotificationGroupManager,
    NotificationGroup,
    GroupedNotification,
    CustomMessageBuilder,
};

use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use tracing::{info, debug, warn, error};

/// Notification channel types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum NotificationChannel {
    Log,
    Webhook,
    Telegram,
    Discord,
    Email,
    Custom(String),
}

impl std::fmt::Display for NotificationChannel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NotificationChannel::Log => write!(f, "log"),
            NotificationChannel::Webhook => write!(f, "webhook"),
            NotificationChannel::Telegram => write!(f, "telegram"),
            NotificationChannel::Discord => write!(f, "discord"),
            NotificationChannel::Email => write!(f, "email"),
            NotificationChannel::Custom(s) => write!(f, "custom:{}", s),
        }
    }
}

/// Notification priority
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum NotificationPriority {
    Low,
    Normal,
    High,
    Critical,
}

/// Notification message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub channel: NotificationChannel,
    pub priority: NotificationPriority,
    pub title: String,
    pub message: String,
    pub data: Option<serde_json::Value>,
    pub timestamp: i64,
}

impl Notification {
    pub fn new(channel: NotificationChannel, title: &str, message: &str) -> Self {
        Self {
            channel,
            priority: NotificationPriority::Normal,
            title: title.to_string(),
            message: message.to_string(),
            data: None,
            timestamp: chrono::Utc::now().timestamp_millis(),
        }
    }
    
    pub fn with_priority(mut self, priority: NotificationPriority) -> Self {
        self.priority = priority;
        self
    }
    
    pub fn with_data(mut self, data: serde_json::Value) -> Self {
        self.data = Some(data);
        self
    }
}

/// Notification handler trait
#[async_trait::async_trait]
pub trait NotificationHandler: Send + Sync {
    /// Send notification
    async fn send(&self, notification: &Notification) -> Result<(), String>;
    
    /// Get handler name
    fn name(&self) -> &str;
    
    /// Get supported channel
    fn channel(&self) -> NotificationChannel;
}

/// Notification manager
pub struct NotificationManager {
    handlers: HashMap<NotificationChannel, Box<dyn NotificationHandler>>,
    enabled: bool,
    history: Vec<Notification>,
    max_history: usize,
}

impl NotificationManager {
    pub fn new(max_history: usize) -> Self {
        Self {
            handlers: HashMap::new(),
            enabled: true,
            history: Vec::new(),
            max_history,
        }
    }
    
    /// Register notification handler
    pub fn register_handler(&mut self, handler: Box<dyn NotificationHandler>) {
        let channel = handler.channel();
        info!("Registered notification handler for channel: {}", channel);
        self.handlers.insert(channel, handler);
    }
    
    /// Send notification
    pub async fn notify(&mut self, notification: Notification) {
        if !self.enabled {
            debug!("Notifications disabled, skipping");
            return;
        }
        
        debug!("Sending notification: {} - {}", notification.title, notification.message);
        
        // Store in history
        self.history.push(notification.clone());
        if self.history.len() > self.max_history {
            self.history.remove(0);
        }
        
        // Send via handler
        if let Some(handler) = self.handlers.get(&notification.channel) {
            let result: Result<(), String> = handler.send(&notification).await;
            if let Err(e) = result {
                error!("Failed to send notification via {}: {}", handler.name(), e);
            }
        } else {
            warn!("No handler registered for channel: {}", notification.channel);
        }
    }
    
    /// Send trade opened notification
    pub async fn notify_trade_opened(&mut self, pair: &str, price: f64, amount: f64) {
        let notification = Notification::new(
            NotificationChannel::Log,
            "Trade Opened",
            &format!("Opened {} at {} with amount {}", pair, price, amount),
        )
        .with_priority(NotificationPriority::Normal)
        .with_data(serde_json::json!({
            "pair": pair,
            "price": price,
            "amount": amount
        }));
        
        self.notify(notification).await;
    }
    
    /// Send trade closed notification
    pub async fn notify_trade_closed(&mut self, pair: &str, profit: f64, profit_pct: f64) {
        let priority = if profit < 0.0 {
            NotificationPriority::High
        } else {
            NotificationPriority::Normal
        };
        
        let notification = Notification::new(
            NotificationChannel::Log,
            "Trade Closed",
            &format!("Closed {} with profit: {:.2} ({:.2}%)", pair, profit, profit_pct),
        )
        .with_priority(priority)
        .with_data(serde_json::json!({
            "pair": pair,
            "profit": profit,
            "profit_pct": profit_pct
        }));
        
        self.notify(notification).await;
    }
    
    /// Send stoploss notification
    pub async fn notify_stoploss(&mut self, pair: &str, price: f64, loss: f64) {
        let notification = Notification::new(
            NotificationChannel::Log,
            "Stoploss Hit",
            &format!("Stoploss triggered for {} at {} (loss: {:.2})", pair, price, loss),
        )
        .with_priority(NotificationPriority::High)
        .with_data(serde_json::json!({
            "pair": pair,
            "price": price,
            "loss": loss
        }));
        
        self.notify(notification).await;
    }
    
    /// Send custom notification
    pub async fn notify_custom(&mut self, title: &str, message: &str, priority: NotificationPriority) {
        let notification = Notification::new(
            NotificationChannel::Log,
            title,
            message,
        )
        .with_priority(priority);
        
        self.notify(notification).await;
    }
    
    /// Get notification history
    pub fn get_history(&self) -> &[Notification] {
        &self.history
    }
    
    /// Enable notifications
    pub fn enable(&mut self) {
        self.enabled = true;
        info!("Notifications enabled");
    }
    
    /// Disable notifications
    pub fn disable(&mut self) {
        self.enabled = false;
        info!("Notifications disabled");
    }
}

/// Log notification handler
pub struct LogNotificationHandler;

#[async_trait::async_trait]
impl NotificationHandler for LogNotificationHandler {
    async fn send(&self, notification: &Notification) -> Result<(), String> {
        match notification.priority {
            NotificationPriority::Low => debug!("[NOTIFICATION] {}", notification.message),
            NotificationPriority::Normal => info!("[NOTIFICATION] {}", notification.message),
            NotificationPriority::High => warn!("[NOTIFICATION] {}", notification.message),
            NotificationPriority::Critical => error!("[NOTIFICATION] {}", notification.message),
        }
        Ok(())
    }
    
    fn name(&self) -> &str {
        "LogNotificationHandler"
    }
    
    fn channel(&self) -> NotificationChannel {
        NotificationChannel::Log
    }
}

/// Webhook notification handler
pub struct WebhookNotificationHandler {
    sender: WebhookSender,
}

impl WebhookNotificationHandler {
    pub fn new(configs: Vec<WebhookConfig>) -> Self {
        Self {
            sender: WebhookSender::new(configs),
        }
    }
}

#[async_trait::async_trait]
impl NotificationHandler for WebhookNotificationHandler {
    async fn send(&self, notification: &Notification) -> Result<(), String> {
        let message = WebhookMessage::new(
            &format!("notification.{}", notification.title.to_lowercase().replace(' ', "_")),
            serde_json::json!({
                "title": notification.title,
                "message": notification.message,
                "priority": format!("{:?}", notification.priority),
                "data": notification.data,
            }),
        );
        
        self.sender.send(&message).await;
        Ok(())
    }
    
    fn name(&self) -> &str {
        "WebhookNotificationHandler"
    }
    
    fn channel(&self) -> NotificationChannel {
        NotificationChannel::Webhook
    }
}

/// Telegram notification handler
pub struct TelegramNotificationHandler {
    pub bot_token: String,
    pub chat_id: String,
}

#[async_trait::async_trait]
impl NotificationHandler for TelegramNotificationHandler {
    async fn send(&self, notification: &Notification) -> Result<(), String> {
        // TODO: Implement Telegram notification
        debug!("Would send Telegram message: {}", notification.message);
        Ok(())
    }
    
    fn name(&self) -> &str {
        "TelegramNotificationHandler"
    }
    
    fn channel(&self) -> NotificationChannel {
        NotificationChannel::Telegram
    }
}

/// Discord notification handler
pub struct DiscordNotificationHandler {
    client: DiscordClient,
}

impl DiscordNotificationHandler {
    pub fn new(config: DiscordConfig) -> Self {
        Self {
            client: DiscordClient::new(config),
        }
    }
}

#[async_trait::async_trait]
impl NotificationHandler for DiscordNotificationHandler {
    async fn send(&self, notification: &Notification) -> Result<(), String> {
        let color = match notification.priority {
            NotificationPriority::Low => 0x95a5a6,     // Gray
            NotificationPriority::Normal => 0x3498db,  // Blue
            NotificationPriority::High => 0xe67e22,    // Orange
            NotificationPriority::Critical => 0xe74c3c, // Red
        };

        let embed = DiscordEmbed {
            title: Some(notification.title.clone()),
            description: Some(notification.message.clone()),
            color: Some(color),
            fields: notification.data.as_ref().map(|data| {
                vec![DiscordEmbedField {
                    name: "Data".to_string(),
                    value: serde_json::to_string_pretty(data).unwrap_or_default(),
                    inline: false,
                }]
            }),
            footer: Some(DiscordEmbedFooter {
                text: "Zuoyou Bot".to_string(),
                icon_url: None,
            }),
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
        };

        self.client.send_embed(embed).await
    }
    
    fn name(&self) -> &str {
        "DiscordNotificationHandler"
    }
    
    fn channel(&self) -> NotificationChannel {
        NotificationChannel::Discord
    }
}
