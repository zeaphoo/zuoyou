/// Phase 11: Notification Integrations
/// Complete Telegram, Discord, and Webhook notification implementations

use crate::config::Config;
use crate::rpc::types::RPCMessage;
use crate::errors::Result;
use reqwest::Client;
use serde_json::json;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, debug, warn, error};

// =========================================================================
// Notification Handler Trait
// =========================================================================

/// Notification handler trait - implement this for each notification channel
pub trait NotificationChannelHandler: Send + Sync {
    /// Send a notification message
    fn send_notification(&self, message: &str) -> Result<()>;

    /// Send a notification with a specific title
    fn send_titled_notification(&self, title: &str, message: &str) -> Result<()>;

    /// Send an RPC message (converted to channel-specific format)
    fn send_rpc_message(&self, msg: &RPCMessage) -> Result<()>;

    /// Get the channel name
    fn channel_name(&self) -> &str;

    /// Check if this channel is enabled
    fn is_enabled(&self) -> bool;

    /// Format an RPC message for this channel
    fn format_message(&self, msg: &RPCMessage) -> String;
}

// =========================================================================
// Telegram Notification
// =========================================================================

/// Telegram notification configuration
#[derive(Debug, Clone)]
pub struct TelegramConfig {
    pub bot_token: String,
    pub chat_id: String,
    pub parse_mode: String, // "HTML", "Markdown", "MarkdownV2"
    pub notification_settings: TelegramNotificationSettings,
}

impl TelegramConfig {
    pub fn from_config(config: &Config) -> Option<Self> {
        config.telegram.as_ref().map(|tg| Self {
            bot_token: tg.token.clone(),
            chat_id: tg.chat_id.clone(),
            parse_mode: "HTML".to_string(),
            notification_settings: TelegramNotificationSettings::default(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct TelegramNotificationSettings {
    pub entry: bool,
    pub entry_cancel: bool,
    pub entry_fill: bool,
    pub exit: bool,
    pub exit_cancel: bool,
    pub exit_fill: bool,
    pub status: bool,
    pub warning: bool,
}

impl Default for TelegramNotificationSettings {
    fn default() -> Self {
        Self {
            entry: true,
            entry_cancel: true,
            entry_fill: true,
            exit: true,
            exit_cancel: true,
            exit_fill: true,
            status: true,
            warning: true,
        }
    }
}

/// Telegram notification handler
pub struct TelegramNotification {
    config: TelegramConfig,
    client: Client,
    enabled: bool,
    message_queue: RwLock<Vec<String>>,
    max_queue_size: usize,
}

impl TelegramNotification {
    pub fn new(config: TelegramConfig) -> Self {
        let enabled = !config.bot_token.is_empty() && !config.chat_id.is_empty();

        Self {
            config,
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .unwrap_or_default(),
            enabled,
            message_queue: RwLock::new(Vec::new()),
            max_queue_size: 100,
        }
    }

    /// Send message to Telegram API
    async fn send_telegram_message(&self, text: &str, parse_mode: &str) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }

        let url = format!(
            "https://api.telegram.org/bot{}/sendMessage",
            self.config.bot_token
        );

        let body = json!({
            "chat_id": self.config.chat_id,
            "text": text,
            "parse_mode": parse_mode,
            "disable_web_page_preview": true,
        });

        match self.client.post(&url).json(&body).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    debug!("Telegram message sent successfully");
                    Ok(())
                } else {
                    let status = response.status();
                    let body = response.text().await.unwrap_or_default();
                    Err(crate::errors::ZuoyouError::Notification(format!(
                        "Telegram API error: {} - {}", status, body
                    )))
                }
            }
            Err(e) => Err(crate::errors::ZuoyouError::Notification(format!(
                "Failed to send Telegram message: {}", e
            ))),
        }
    }

    /// Send a message with keyboard buttons (inline keyboard)
    pub async fn send_with_keyboard(&self, text: &str, buttons: Vec<Vec<(&str, &str)>>) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }

        let url = format!(
            "https://api.telegram.org/bot{}/sendMessage",
            self.config.bot_token
        );

        let inline_keyboard: Vec<Vec<serde_json::Value>> = buttons
            .iter()
            .map(|row| {
                row.iter()
                    .map(|(label, callback)| {
                        json!({
                            "text": label,
                            "callback_data": callback,
                        })
                    })
                    .collect()
            })
            .collect();

        let body = json!({
            "chat_id": self.config.chat_id,
            "text": text,
            "parse_mode": self.config.parse_mode,
            "reply_markup": json!({
                "inline_keyboard": inline_keyboard,
            }),
        });

        match self.client.post(&url).json(&body).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    Ok(())
                } else {
                    Err(crate::errors::ZuoyouError::Notification(format!(
                        "Telegram API error: {}", response.status()
                    )))
                }
            }
            Err(e) => Err(crate::errors::ZuoyouError::Notification(format!(
                "Failed to send Telegram message with keyboard: {}", e
            ))),
        }
    }

    /// Edit a previously sent message
    pub async fn edit_message(&self, message_id: i64, new_text: &str) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }

        let url = format!(
            "https://api.telegram.org/bot{}/editMessageText",
            self.config.bot_token
        );

        let body = json!({
            "chat_id": self.config.chat_id,
            "message_id": message_id,
            "text": new_text,
            "parse_mode": self.config.parse_mode,
        });

        match self.client.post(&url).json(&body).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    Ok(())
                } else {
                    Err(crate::errors::ZuoyouError::Notification(format!(
                        "Telegram edit error: {}", response.status()
                    )))
                }
            }
            Err(e) => Err(crate::errors::ZuoyouError::Notification(format!(
                "Failed to edit Telegram message: {}", e
            ))),
        }
    }
}

impl NotificationChannelHandler for TelegramNotification {
    fn send_notification(&self, message: &str) -> Result<()> {
        let rt = tokio::runtime::Runtime::new()
            .map_err(|e| crate::errors::ZuoyouError::Notification(format!("Failed to create runtime: {}", e)))?;

        rt.block_on(self.send_telegram_message(message, &self.config.parse_mode))
    }

    fn send_titled_notification(&self, title: &str, message: &str) -> Result<()> {
        let formatted = format!("<b>{}</b>\n\n{}", title, message);
        self.send_notification(&formatted)
    }

    fn send_rpc_message(&self, msg: &RPCMessage) -> Result<()> {
        let formatted = self.format_message(msg);
        if !formatted.is_empty() {
            self.send_notification(&formatted)
        } else {
            Ok(())
        }
    }

    fn channel_name(&self) -> &str {
        "telegram"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn format_message(&self, msg: &RPCMessage) -> String {
        let msg_type = msg.msg_type.to_string();
        let message = msg.data.get("message").cloned().unwrap_or_default();

        match msg_type.as_str() {
            "entry" | "entry_fill" => {
                let pair = msg.data.get("pair").cloned().unwrap_or_default();
                let rate = msg.data.get("open_rate").cloned().unwrap_or_default();
                let stake = msg.data.get("stake_amount").cloned().unwrap_or_default();
                let direction = msg.data.get("direction").cloned().unwrap_or_default();
                format!(
                    "📈 <b>ENTRY FILL</b>\n\n{} {}\nRate: {}\nStake: {}\n\n{}",
                    direction, pair, rate, stake, message
                )
            }
            "exit" | "exit_fill" => {
                let pair = msg.data.get("pair").cloned().unwrap_or_default();
                let profit_pct = msg.data.get("profit_pct").cloned().unwrap_or_default();
                let profit_abs = msg.data.get("profit_abs").cloned().unwrap_or_default();
                let exit_reason = msg.data.get("exit_reason").cloned().unwrap_or_default();
                let duration = msg.data.get("duration").cloned().unwrap_or_default();
                format!(
                    "📉 <b>EXIT FILL</b>\n\n{}\nProfit: {}% ({})\nReason: {}\nDuration: {}m\n\n{}",
                    pair, profit_pct, profit_abs, exit_reason, duration, message
                )
            }
            "entry_cancel" | "exit_cancel" => {
                let pair = msg.data.get("pair").cloned().unwrap_or_default();
                let reason = msg.data.get("reason").cloned().unwrap_or_default();
                format!(
                    "❌ <b>ORDER CANCELLED</b>\n\n{}\nReason: {}\n\n{}",
                    pair, reason, message
                )
            }
            "warning" | "exception" => {
                format!(
                    "⚠️ <b>WARNING</b>\n\n{}",
                    message
                )
            }
            "startup" => {
                let strategy = msg.data.get("strategy").cloned().unwrap_or_default();
                let exchange = msg.data.get("exchange").cloned().unwrap_or_default();
                format!(
                    "🚀 <b>BOT STARTED</b>\n\nStrategy: {}\nExchange: {}\n\n{}",
                    strategy, exchange, message
                )
            }
            "status" => {
                message
            }
            _ => message,
        }
    }
}

// =========================================================================
// Discord Notification
// =========================================================================

/// Discord notification configuration
#[derive(Debug, Clone)]
pub struct DiscordConfig {
    pub webhook_url: String,
    pub username: Option<String>,
    pub avatar_url: Option<String>,
}

/// Discord notification handler
pub struct DiscordNotification {
    config: DiscordConfig,
    client: Client,
    enabled: bool,
}

impl DiscordNotification {
    pub fn new(config: DiscordConfig) -> Self {
        let enabled = !config.webhook_url.is_empty();

        Self {
            config,
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .unwrap_or_default(),
            enabled,
        }
    }

    /// Send a message to Discord via webhook
    async fn send_discord_message(&self, content: &str, embed: Option<serde_json::Value>) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }

        let mut body = json!({
            "content": content,
        });

        if let Some(username) = &self.config.username {
            body["username"] = json!(username);
        }

        if let Some(avatar_url) = &self.config.avatar_url {
            body["avatar_url"] = json!(avatar_url);
        }

        if let Some(embed_obj) = embed {
            body["embeds"] = json!([embed_obj]);
        }

        match self.client.post(&self.config.webhook_url).json(&body).send().await {
            Ok(response) => {
                if response.status().is_success() || response.status().as_u16() == 204 {
                    debug!("Discord message sent successfully");
                    Ok(())
                } else {
                    let status = response.status();
                    let body = response.text().await.unwrap_or_default();
                    Err(crate::errors::ZuoyouError::Notification(format!(
                        "Discord API error: {} - {}", status, body
                    )))
                }
            }
            Err(e) => Err(crate::errors::ZuoyouError::Notification(format!(
                "Failed to send Discord message: {}", e
            ))),
        }
    }

    /// Create a Discord embed for trade notifications
    fn create_trade_embed(
        title: &str,
        description: &str,
        color: u32,
        fields: Vec<(String, String, bool)>,
    ) -> serde_json::Value {
        let fields_json: Vec<serde_json::Value> = fields
            .iter()
            .map(|(name, value, inline)| {
                json!({
                    "name": name,
                    "value": value,
                    "inline": inline,
                })
            })
            .collect();

        json!({
            "title": title,
            "description": description,
            "color": color,
            "fields": fields_json,
            "timestamp": chrono::Utc::now().to_rfc3339(),
        })
    }
}

impl NotificationChannelHandler for DiscordNotification {
    fn send_notification(&self, message: &str) -> Result<()> {
        let rt = tokio::runtime::Runtime::new()
            .map_err(|e| crate::errors::ZuoyouError::Notification(format!("Failed to create runtime: {}", e)))?;

        rt.block_on(self.send_discord_message(message, None))
    }

    fn send_titled_notification(&self, title: &str, message: &str) -> Result<()> {
        let rt = tokio::runtime::Runtime::new()
            .map_err(|e| crate::errors::ZuoyouError::Notification(format!("Failed to create runtime: {}", e)))?;

        let embed = Self::create_trade_embed(
            title,
            message,
            0x00ff00,
            vec![],
        );

        rt.block_on(self.send_discord_message("", Some(embed)))
    }

    fn send_rpc_message(&self, msg: &RPCMessage) -> Result<()> {
        let rt = tokio::runtime::Runtime::new()
            .map_err(|e| crate::errors::ZuoyouError::Notification(format!("Failed to create runtime: {}", e)))?;

        let msg_type = msg.msg_type.to_string();

        let (title, color, fields, description) = match msg_type.as_str() {
            "entry" | "entry_fill" => {
                let pair = msg.data.get("pair").cloned().unwrap_or_default();
                let rate = msg.data.get("open_rate").cloned().unwrap_or_default();
                let stake = msg.data.get("stake_amount").cloned().unwrap_or_default();
                let direction = msg.data.get("direction").cloned().unwrap_or_default();
                let leverage = msg.data.get("leverage").cloned().unwrap_or_default();

                (
                    format!("📈 {} ENTRY", direction),
                    0x00ff00,
                    vec![
                        ("Pair".to_string(), pair, true),
                        ("Rate".to_string(), rate, true),
                        ("Stake".to_string(), stake, true),
                        ("Leverage".to_string(), leverage, true),
                    ],
                    msg.data.get("message").cloned().unwrap_or_default(),
                )
            }
            "exit" | "exit_fill" => {
                let pair = msg.data.get("pair").cloned().unwrap_or_default();
                let profit_pct = msg.data.get("profit_pct").cloned().unwrap_or_default();
                let profit_abs = msg.data.get("profit_abs").cloned().unwrap_or_default();
                let exit_reason = msg.data.get("exit_reason").cloned().unwrap_or_default();
                let duration = msg.data.get("duration").cloned().unwrap_or_default();

                // Green if profit, red if loss
                let color = if profit_pct.starts_with('-') { 0xff0000 } else { 0x00ff00 };

                (
                    "📉 EXIT".to_string(),
                    color,
                    vec![
                        ("Pair".to_string(), pair, true),
                        ("Profit".to_string(), format!("{}%", profit_pct), true),
                        ("Profit $".to_string(), profit_abs, true),
                        ("Reason".to_string(), exit_reason, true),
                        ("Duration".to_string(), format!("{}m", duration), true),
                    ],
                    msg.data.get("message").cloned().unwrap_or_default(),
                )
            }
            "warning" => {
                (
                    "⚠️ Warning".to_string(),
                    0xffaa00,
                    vec![],
                    msg.data.get("message").cloned().unwrap_or_default(),
                )
            }
            "startup" => {
                let strategy = msg.data.get("strategy").cloned().unwrap_or_default();
                let exchange = msg.data.get("exchange").cloned().unwrap_or_default();
                (
                    "🚀 Bot Started".to_string(),
                    0x00aaff,
                    vec![
                        ("Strategy".to_string(), strategy, true),
                        ("Exchange".to_string(), exchange, true),
                    ],
                    msg.data.get("message").cloned().unwrap_or_default(),
                )
            }
            _ => {
                (
                    "ZuoyouTrade".to_string(),
                    0x888888,
                    vec![],
                    msg.data.get("message").cloned().unwrap_or_default(),
                )
            }
        };

        let embed = Self::create_trade_embed(&title, &description, color, fields);

        rt.block_on(self.send_discord_message("", Some(embed)))
    }

    fn channel_name(&self) -> &str {
        "discord"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn format_message(&self, msg: &RPCMessage) -> String {
        msg.data.get("message").cloned().unwrap_or_default()
    }
}

// =========================================================================
// Webhook Notification
// =========================================================================

/// Webhook notification configuration
#[derive(Debug, Clone)]
pub struct WebhookConfig {
    pub url: String,
    pub method: String, // "POST", "PUT"
    pub headers: std::collections::HashMap<String, String>,
    pub format: String, // "json", "form"
    pub retries: u32,
    pub retry_delay_ms: u64,
}

impl WebhookConfig {
    pub fn from_config(config: &Config) -> Option<Self> {
        // Check if webhook URL is configured in external config
        // This would typically come from a custom config section
        None
    }
}

/// Webhook notification handler
pub struct WebhookNotification {
    config: WebhookConfig,
    client: Client,
    enabled: bool,
}

impl WebhookNotification {
    pub fn new(config: WebhookConfig) -> Self {
        let enabled = !config.url.is_empty();

        Self {
            config,
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .unwrap_or_default(),
            enabled,
        }
    }

    /// Send a webhook notification
    async fn send_webhook(&self, data: &serde_json::Value) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }

        let mut last_error = None;
        for attempt in 0..=self.config.retries {
            if attempt > 0 {
                tokio::time::sleep(std::time::Duration::from_millis(self.config.retry_delay_ms)).await;
                debug!("Webhook retry attempt {}/{}", attempt, self.config.retries);
            }

            // Rebuild request for each attempt
            let mut request = match self.config.method.as_str() {
                "PUT" => self.client.put(&self.config.url),
                _ => self.client.post(&self.config.url),
            };

            for (key, value) in &self.config.headers {
                request = request.header(key, value);
            }

            match request
                .json(data)
                .send()
                .await
            {
                Ok(response) => {
                    if response.status().is_success() {
                        debug!("Webhook sent successfully");
                        return Ok(());
                    } else {
                        last_error = Some(format!("HTTP {}", response.status()));
                    }
                }
                Err(e) => {
                    last_error = Some(e.to_string());
                }
            }
        }

        Err(crate::errors::ZuoyouError::Notification(format!(
            "Webhook failed after {} retries: {:?}",
            self.config.retries,
            last_error
        )))
    }
}

impl NotificationChannelHandler for WebhookNotification {
    fn send_notification(&self, message: &str) -> Result<()> {
        let rt = tokio::runtime::Runtime::new()
            .map_err(|e| crate::errors::ZuoyouError::Notification(format!("Failed to create runtime: {}", e)))?;

        let data = json!({
            "message": message,
            "type": "notification",
            "timestamp": chrono::Utc::now().to_rfc3339(),
        });

        rt.block_on(self.send_webhook(&data))
    }

    fn send_titled_notification(&self, title: &str, message: &str) -> Result<()> {
        let rt = tokio::runtime::Runtime::new()
            .map_err(|e| crate::errors::ZuoyouError::Notification(format!("Failed to create runtime: {}", e)))?;

        let data = json!({
            "title": title,
            "message": message,
            "type": "notification",
            "timestamp": chrono::Utc::now().to_rfc3339(),
        });

        rt.block_on(self.send_webhook(&data))
    }

    fn send_rpc_message(&self, msg: &RPCMessage) -> Result<()> {
        let rt = tokio::runtime::Runtime::new()
            .map_err(|e| crate::errors::ZuoyouError::Notification(format!("Failed to create runtime: {}", e)))?;

        let mut data = serde_json::Map::new();
        data.insert("type".to_string(), json!(msg.msg_type.to_string()));
        data.insert("timestamp".to_string(), json!(chrono::Utc::now().to_rfc3339()));

        for (key, value) in &msg.data {
            data.insert(key.clone(), json!(value));
        }

        rt.block_on(self.send_webhook(&serde_json::Value::Object(data)))
    }

    fn channel_name(&self) -> &str {
        "webhook"
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn format_message(&self, msg: &RPCMessage) -> String {
        msg.data.get("message").cloned().unwrap_or_default()
    }
}

// =========================================================================
// Notification Manager
// =========================================================================

/// Manages multiple notification channels
pub struct NotificationManager {
    channels: Vec<Box<dyn NotificationChannelHandler>>,
}

impl NotificationManager {
    pub fn new() -> Self {
        Self {
            channels: Vec::new(),
        }
    }

    /// Add a notification channel
    pub fn add_channel(&mut self, channel: Box<dyn NotificationChannelHandler>) {
        if channel.is_enabled() {
            info!("Adding notification channel: {}", channel.channel_name());
            self.channels.push(channel);
        } else {
            debug!("Skipping disabled notification channel: {}", channel.channel_name());
        }
    }

    /// Create notification manager from config
    pub fn from_config(config: &Config) -> Self {
        let mut manager = Self::new();

        // Add Telegram if configured
        if let Some(tg_config) = TelegramConfig::from_config(config) {
            manager.add_channel(Box::new(TelegramNotification::new(tg_config)));
        }

        // Add Discord if webhook URL is configured
        // This would come from a custom config section
        // if let Some(discord_config) = DiscordConfig::from_config(config) {
        //     manager.add_channel(Box::new(DiscordNotification::new(discord_config)));
        // }

        // Add Webhook if configured
        // if let Some(webhook_config) = WebhookConfig::from_config(config) {
        //     manager.add_channel(Box::new(WebhookNotification::new(webhook_config)));
        // }

        manager
    }

    /// Send notification to all channels
    pub fn notify_all(&self, message: &str) {
        for channel in &self.channels {
            if let Err(e) = channel.send_notification(message) {
                warn!(
                    "Failed to send notification via {}: {}",
                    channel.channel_name(),
                    e
                );
            }
        }
    }

    /// Send titled notification to all channels
    pub fn notify_titled_all(&self, title: &str, message: &str) {
        for channel in &self.channels {
            if let Err(e) = channel.send_titled_notification(title, message) {
                warn!(
                    "Failed to send titled notification via {}: {}",
                    channel.channel_name(),
                    e
                );
            }
        }
    }

    /// Send RPC message to all channels
    pub fn notify_rpc_all(&self, msg: &RPCMessage) {
        for channel in &self.channels {
            if let Err(e) = channel.send_rpc_message(msg) {
                warn!(
                    "Failed to send RPC notification via {}: {}",
                    channel.channel_name(),
                    e
                );
            }
        }
    }

    /// Get number of active channels
    pub fn channel_count(&self) -> usize {
        self.channels.len()
    }

    /// Get channel names
    pub fn channel_names(&self) -> Vec<&str> {
        self.channels.iter().map(|c| c.channel_name()).collect()
    }
}

impl Default for NotificationManager {
    fn default() -> Self {
        Self::new()
    }
}
