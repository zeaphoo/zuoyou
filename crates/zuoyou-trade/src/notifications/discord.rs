/// Discord integration module
/// Sends notifications and interacts with Discord bot API
use serde::{Deserialize, Serialize};
use tracing::{info, debug, error};

/// Discord configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscordConfig {
    /// Discord bot token
    pub bot_token: String,
    /// Channel ID for notifications
    pub channel_id: String,
    /// Enable Discord notifications
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// Send trade notifications
    #[serde(default = "default_true")]
    pub notify_trades: bool,
    /// Send status updates
    #[serde(default = "default_true")]
    pub notify_status: bool,
    /// Send error notifications
    #[serde(default = "default_true")]
    pub notify_errors: bool,
    /// Custom webhook URL (optional)
    pub webhook_url: Option<String>,
}

fn default_true() -> bool { true }

/// Discord message embed
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscordEmbed {
    /// Embed title
    pub title: Option<String>,
    /// Embed description
    pub description: Option<String>,
    /// Embed color (decimal representation)
    pub color: Option<u32>,
    /// Fields
    pub fields: Option<Vec<DiscordEmbedField>>,
    /// Footer text
    pub footer: Option<DiscordEmbedFooter>,
    /// Timestamp
    pub timestamp: Option<String>,
}

/// Discord embed field
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscordEmbedField {
    /// Field name
    pub name: String,
    /// Field value
    pub value: String,
    /// Display inline
    #[serde(default)]
    pub inline: bool,
}

/// Discord embed footer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscordEmbedFooter {
    /// Footer text
    pub text: String,
    /// Icon URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
}

/// Discord message payload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscordMessage {
    /// Message content
    pub content: Option<String>,
    /// Embeds
    pub embeds: Option<Vec<DiscordEmbed>>,
}

/// Discord notification type
pub enum NotificationType {
    TradeEntry,
    TradeExit,
    StatusUpdate,
    Error,
    Warning,
    Info,
}

/// Discord client
pub struct DiscordClient {
    config: DiscordConfig,
    client: reqwest::Client,
    message_count: std::sync::atomic::AtomicUsize,
    error_count: std::sync::atomic::AtomicUsize,
}

impl DiscordClient {
    /// Create new Discord client
    pub fn new(config: DiscordConfig) -> Self {
        Self {
            config,
            client: reqwest::Client::new(),
            message_count: std::sync::atomic::AtomicUsize::new(0),
            error_count: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    /// Send a text message
    pub async fn send_message(&self, content: &str) -> Result<(), String> {
        if !self.config.enabled {
            debug!("Discord notifications are disabled");
            return Ok(());
        }

        let message = DiscordMessage {
            content: Some(content.to_string()),
            embeds: None,
        };

        self.send_to_discord(&message).await
    }

    /// Send an embed message
    pub async fn send_embed(&self, embed: DiscordEmbed) -> Result<(), String> {
        if !self.config.enabled {
            debug!("Discord notifications are disabled");
            return Ok(());
        }

        let message = DiscordMessage {
            content: None,
            embeds: Some(vec![embed]),
        };

        self.send_to_discord(&message).await
    }

    /// Send multiple embeds
    pub async fn send_embeds(&self, embeds: Vec<DiscordEmbed>) -> Result<(), String> {
        if !self.config.enabled {
            debug!("Discord notifications are disabled");
            return Ok(());
        }

        let message = DiscordMessage {
            content: None,
            embeds: Some(embeds),
        };

        self.send_to_discord(&message).await
    }

    /// Send trade entry notification
    pub async fn notify_trade_entry(
        &self,
        pair: &str,
        side: &str,
        amount: f64,
        price: f64,
        strategy: &str,
        tag: Option<&str>,
    ) -> Result<(), String> {
        if !self.config.notify_trades {
            return Ok(());
        }

        let mut fields = vec![
            DiscordEmbedField {
                name: "Pair".to_string(),
                value: pair.to_string(),
                inline: true,
            },
            DiscordEmbedField {
                name: "Side".to_string(),
                value: side.to_string(),
                inline: true,
            },
            DiscordEmbedField {
                name: "Amount".to_string(),
                value: format!("{}", amount),
                inline: true,
            },
            DiscordEmbedField {
                name: "Price".to_string(),
                value: format!("{}", price),
                inline: true,
            },
            DiscordEmbedField {
                name: "Strategy".to_string(),
                value: strategy.to_string(),
                inline: true,
            },
        ];

        if let Some(tag) = tag {
            fields.push(DiscordEmbedField {
                name: "Tag".to_string(),
                value: tag.to_string(),
                inline: true,
            });
        }

        let total = amount * price;
        fields.push(DiscordEmbedField {
            name: "Total".to_string(),
            value: format!("{:.2}", total),
            inline: true,
        });

        let embed = DiscordEmbed {
            title: Some("🟢 New Trade Entry".to_string()),
            description: Some(format!("**{}** position opened on **{}**", side, pair)),
            color: Some(0x00ff00), // Green
            fields: Some(fields),
            footer: Some(DiscordEmbedFooter {
                text: "Zuoyou Bot".to_string(),
                icon_url: None,
            }),
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
        };

        self.send_embed(embed).await
    }

    /// Send trade exit notification
    pub async fn notify_trade_exit(
        &self,
        pair: &str,
        side: &str,
        amount: f64,
        open_price: f64,
        close_price: f64,
        profit: f64,
        profit_pct: f64,
        exit_reason: &str,
    ) -> Result<(), String> {
        if !self.config.notify_trades {
            return Ok(());
        }

        let profit_color = if profit_pct >= 0.0 { 0x00ff00 } else { 0xff0000 };
        let profit_emoji = if profit_pct >= 0.0 { "📈" } else { "📉" };

        let embed = DiscordEmbed {
            title: Some(format!("{} Trade Closed", profit_emoji)),
            description: Some(format!("**{}** position closed on **{}**", side, pair)),
            color: Some(profit_color),
            fields: Some(vec![
                DiscordEmbedField {
                    name: "Pair".to_string(),
                    value: pair.to_string(),
                    inline: true,
                },
                DiscordEmbedField {
                    name: "Amount".to_string(),
                    value: format!("{}", amount),
                    inline: true,
                },
                DiscordEmbedField {
                    name: "Open Price".to_string(),
                    value: format!("{}", open_price),
                    inline: true,
                },
                DiscordEmbedField {
                    name: "Close Price".to_string(),
                    value: format!("{}", close_price),
                    inline: true,
                },
                DiscordEmbedField {
                    name: "Profit".to_string(),
                    value: format!("{:.2} ({:.2}%)", profit, profit_pct),
                    inline: true,
                },
                DiscordEmbedField {
                    name: "Exit Reason".to_string(),
                    value: exit_reason.to_string(),
                    inline: true,
                },
            ]),
            footer: Some(DiscordEmbedFooter {
                text: "Zuoyou Bot".to_string(),
                icon_url: None,
            }),
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
        };

        self.send_embed(embed).await
    }

    /// Send status update
    pub async fn notify_status(
        &self,
        status: &str,
        details: Option<&str>,
    ) -> Result<(), String> {
        if !self.config.notify_status {
            return Ok(());
        }

        let embed = DiscordEmbed {
            title: Some("📊 Status Update".to_string()),
            description: Some(status.to_string()),
            color: Some(0x3498db), // Blue
            fields: details.map(|d| {
                vec![DiscordEmbedField {
                    name: "Details".to_string(),
                    value: d.to_string(),
                    inline: false,
                }]
            }),
            footer: Some(DiscordEmbedFooter {
                text: "Zuoyou Bot".to_string(),
                icon_url: None,
            }),
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
        };

        self.send_embed(embed).await
    }

    /// Send error notification
    pub async fn notify_error(&self, error: &str, context: Option<&str>) -> Result<(), String> {
        if !self.config.notify_errors {
            return Ok(());
        }

        let mut fields = vec![DiscordEmbedField {
            name: "Error".to_string(),
            value: error.to_string(),
            inline: false,
        }];

        if let Some(ctx) = context {
            fields.push(DiscordEmbedField {
                name: "Context".to_string(),
                value: ctx.to_string(),
                inline: false,
            });
        }

        let embed = DiscordEmbed {
            title: Some("❌ Error Occurred".to_string()),
            description: None,
            color: Some(0xff0000), // Red
            fields: Some(fields),
            footer: Some(DiscordEmbedFooter {
                text: "Zuoyou Bot".to_string(),
                icon_url: None,
            }),
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
        };

        self.send_embed(embed).await
    }

    /// Send warning notification
    pub async fn notify_warning(&self, warning: &str) -> Result<(), String> {
        let embed = DiscordEmbed {
            title: Some("⚠️ Warning".to_string()),
            description: Some(warning.to_string()),
            color: Some(0xffa500), // Orange
            fields: None,
            footer: Some(DiscordEmbedFooter {
                text: "Zuoyou Bot".to_string(),
                icon_url: None,
            }),
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
        };

        self.send_embed(embed).await
    }

    /// Send info notification
    pub async fn notify_info(&self, info: &str) -> Result<(), String> {
        let embed = DiscordEmbed {
            title: Some("ℹ️ Information".to_string()),
            description: Some(info.to_string()),
            color: Some(0x3498db), // Blue
            fields: None,
            footer: Some(DiscordEmbedFooter {
                text: "Zuoyou Bot".to_string(),
                icon_url: None,
            }),
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
        };

        self.send_embed(embed).await
    }

    /// Send message to Discord (internal)
    async fn send_to_discord(&self, message: &DiscordMessage) -> Result<(), String> {
        // Use webhook URL if available, otherwise use bot API
        let url = if let Some(ref webhook) = self.config.webhook_url {
            webhook.clone()
        } else {
            format!(
                "https://discord.com/api/v9/channels/{}/messages",
                self.config.channel_id
            )
        };

        let mut request = self.client.post(&url).json(message);

        // Add authorization if using bot API
        if self.config.webhook_url.is_none() {
            request = request.header(
                "Authorization",
                format!("Bot {}", self.config.bot_token),
            );
        }

        match request.send().await {
            Ok(response) => {
                if response.status().is_success() {
                    self.message_count
                        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    debug!("Discord message sent successfully");
                    Ok(())
                } else {
                    let status = response.status();
                    let body = response.text().await.unwrap_or_default();
                    let error_msg = format!("Discord API error: {} - {}", status, body);
                    error!("{}", error_msg);
                    self.error_count
                        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    Err(error_msg)
                }
            }
            Err(e) => {
                let error_msg = format!("Failed to send Discord message: {}", e);
                error!("{}", error_msg);
                self.error_count
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                Err(error_msg)
            }
        }
    }

    /// Get message count
    pub fn get_message_count(&self) -> usize {
        self.message_count.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Get error count
    pub fn get_error_count(&self) -> usize {
        self.error_count.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Test connection
    pub async fn test_connection(&self) -> Result<(), String> {
        info!("Testing Discord connection...");
        self.notify_info("🔔 Test message from Zuoyou Bot").await
    }

    /// Print statistics
    pub fn print_stats(&self) {
        println!("\nDiscord Client Statistics:");
        println!("  Messages sent: {}", self.get_message_count());
        println!("  Errors: {}", self.get_error_count());
        println!("  Enabled: {}", self.config.enabled);
        println!("  Channel: {}", self.config.channel_id);
    }
}

/// Discord notification builder for creating custom notifications
pub struct DiscordNotificationBuilder {
    title: Option<String>,
    description: Option<String>,
    color: u32,
    fields: Vec<DiscordEmbedField>,
    footer: Option<String>,
}

impl DiscordNotificationBuilder {
    /// Create new builder
    pub fn new() -> Self {
        Self {
            title: None,
            description: None,
            color: 0x3498db, // Default blue
            fields: Vec::new(),
            footer: None,
        }
    }

    /// Set title
    pub fn title(mut self, title: &str) -> Self {
        self.title = Some(title.to_string());
        self
    }

    /// Set description
    pub fn description(mut self, desc: &str) -> Self {
        self.description = Some(desc.to_string());
        self
    }

    /// Set color
    pub fn color(mut self, color: u32) -> Self {
        self.color = color;
        self
    }

    /// Add field
    pub fn field(mut self, name: &str, value: &str, inline: bool) -> Self {
        self.fields.push(DiscordEmbedField {
            name: name.to_string(),
            value: value.to_string(),
            inline,
        });
        self
    }

    /// Set footer
    pub fn footer(mut self, footer: &str) -> Self {
        self.footer = Some(footer.to_string());
        self
    }

    /// Build embed
    pub fn build(self) -> DiscordEmbed {
        DiscordEmbed {
            title: self.title,
            description: self.description,
            color: Some(self.color),
            fields: if self.fields.is_empty() {
                None
            } else {
                Some(self.fields)
            },
            footer: self.footer.map(|text| DiscordEmbedFooter {
                text,
                icon_url: None,
            }),
            timestamp: Some(chrono::Utc::now().to_rfc3339()),
        }
    }
}

impl Default for DiscordNotificationBuilder {
    fn default() -> Self {
        Self::new()
    }
}
