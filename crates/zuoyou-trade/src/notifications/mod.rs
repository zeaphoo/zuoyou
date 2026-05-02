pub mod integrations;

pub use integrations::{
    NotificationChannelHandler,
    TelegramConfig,
    TelegramNotificationSettings,
    TelegramNotification,
    DiscordConfig,
    DiscordNotification,
    WebhookConfig,
    WebhookNotification,
    NotificationManager,
};

use serde::{Serialize, Deserialize};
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
