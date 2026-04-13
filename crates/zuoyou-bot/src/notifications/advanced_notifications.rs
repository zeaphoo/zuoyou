/// Advanced notification features
/// Including: Telegram commands, inline keyboard, notification templates,
/// rate limiting, grouping, custom messages
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{info, debug};

// ==================== Telegram Commands ====================

/// Telegram command handler
pub struct TelegramCommandHandler {
    pub commands: HashMap<String, Box<dyn CommandHandler + Send + Sync>>,
}

/// Command handler trait
pub trait CommandHandler {
    fn handle(&self, args: Vec<String>) -> String;
    fn description(&self) -> String;
}

/// Built-in commands
pub enum BuiltInCommand {
    Start,
    Stop,
    Status,
    StatusTable,
    Profit,
    Performance,
    Balance,
    Daily,
    Weekly,
    Monthly,
    Stats,
    Count,
    Trades,
    TradeDetail,
    ForceEnter,
    ForceExit,
    CancelOpenOrder,
    ReloadConfig,
    ShowConfig,
    Whitelist,
    Blacklist,
    Edge,
    Help,
    Version,
    Logs,
}

impl BuiltInCommand {
    pub fn to_command_string(&self) -> String {
        match self {
            BuiltInCommand::Start => "/start".to_string(),
            BuiltInCommand::Stop => "/stop".to_string(),
            BuiltInCommand::Status => "/status".to_string(),
            BuiltInCommand::StatusTable => "/status_table".to_string(),
            BuiltInCommand::Profit => "/profit".to_string(),
            BuiltInCommand::Performance => "/performance".to_string(),
            BuiltInCommand::Balance => "/balance".to_string(),
            BuiltInCommand::Daily => "/daily".to_string(),
            BuiltInCommand::Weekly => "/weekly".to_string(),
            BuiltInCommand::Monthly => "/monthly".to_string(),
            BuiltInCommand::Stats => "/stats".to_string(),
            BuiltInCommand::Count => "/count".to_string(),
            BuiltInCommand::Trades => "/trades".to_string(),
            BuiltInCommand::TradeDetail => "/trade_detail".to_string(),
            BuiltInCommand::ForceEnter => "/forceenter".to_string(),
            BuiltInCommand::ForceExit => "/forceexit".to_string(),
            BuiltInCommand::CancelOpenOrder => "/cancel_open_order".to_string(),
            BuiltInCommand::ReloadConfig => "/reload_config".to_string(),
            BuiltInCommand::ShowConfig => "/show_config".to_string(),
            BuiltInCommand::Whitelist => "/whitelist".to_string(),
            BuiltInCommand::Blacklist => "/blacklist".to_string(),
            BuiltInCommand::Edge => "/edge".to_string(),
            BuiltInCommand::Help => "/help".to_string(),
            BuiltInCommand::Version => "/version".to_string(),
            BuiltInCommand::Logs => "/logs".to_string(),
        }
    }
    
    pub fn description(&self) -> String {
        match self {
            BuiltInCommand::Start => "Start the bot".to_string(),
            BuiltInCommand::Stop => "Stop the bot".to_string(),
            BuiltInCommand::Status => "List active trades".to_string(),
            BuiltInCommand::StatusTable => "List active trades in a table".to_string(),
            BuiltInCommand::Profit => "Show profit statistics".to_string(),
            BuiltInCommand::Performance => "Show performance of pairs".to_string(),
            BuiltInCommand::Balance => "Show account balance".to_string(),
            BuiltInCommand::Daily => "Show daily profit".to_string(),
            BuiltInCommand::Weekly => "Show weekly profit".to_string(),
            BuiltInCommand::Monthly => "Show monthly profit".to_string(),
            BuiltInCommand::Stats => "Show comprehensive statistics".to_string(),
            BuiltInCommand::Count => "Show trade count".to_string(),
            BuiltInCommand::Trades => "Show recent trades".to_string(),
            BuiltInCommand::TradeDetail => "Show detailed trade information".to_string(),
            BuiltInCommand::ForceEnter => "Force entering a trade".to_string(),
            BuiltInCommand::ForceExit => "Force exiting a trade".to_string(),
            BuiltInCommand::CancelOpenOrder => "Cancel open order".to_string(),
            BuiltInCommand::ReloadConfig => "Reload configuration".to_string(),
            BuiltInCommand::ShowConfig => "Show current configuration".to_string(),
            BuiltInCommand::Whitelist => "Show current whitelist".to_string(),
            BuiltInCommand::Blacklist => "Show current blacklist".to_string(),
            BuiltInCommand::Edge => "Show edge information".to_string(),
            BuiltInCommand::Help => "Show help message".to_string(),
            BuiltInCommand::Version => "Show version".to_string(),
            BuiltInCommand::Logs => "Show recent logs".to_string(),
        }
    }
}

// ==================== Telegram Inline Keyboard ====================

/// Inline keyboard builder
pub struct InlineKeyboardBuilder {
    rows: Vec<Vec<InlineKeyboardButton>>,
}

/// Inline keyboard button
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InlineKeyboardButton {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callback_data: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub switch_inline_query: Option<String>,
}

impl InlineKeyboardBuilder {
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
        }
    }
    
    /// Add a row of buttons
    pub fn add_row(&mut self, buttons: Vec<InlineKeyboardButton>) -> &mut Self {
        self.rows.push(buttons);
        self
    }
    
    /// Add single button row
    pub fn add_button(&mut self, text: &str, callback_data: &str) -> &mut Self {
        self.rows.push(vec![InlineKeyboardButton {
            text: text.to_string(),
            callback_data: Some(callback_data.to_string()),
            url: None,
            switch_inline_query: None,
        }]);
        self
    }
    
    /// Add trade control buttons
    pub fn add_trade_controls(&mut self, trade_id: i64) -> &mut Self {
        self.rows.push(vec![
            InlineKeyboardButton {
                text: "✅ Close".to_string(),
                callback_data: Some(format!("close_{}", trade_id)),
                url: None,
                switch_inline_query: None,
            },
            InlineKeyboardButton {
                text: "📊 Detail".to_string(),
                callback_data: Some(format!("detail_{}", trade_id)),
                url: None,
                switch_inline_query: None,
            },
        ]);
        self
    }
    
    /// Add navigation buttons
    pub fn add_navigation(&mut self, page: usize, has_more: bool) -> &mut Self {
        let mut buttons = Vec::new();
        
        if page > 0 {
            buttons.push(InlineKeyboardButton {
                text: "⬅️ Previous".to_string(),
                callback_data: Some(format!("page_{}", page - 1)),
                url: None,
                switch_inline_query: None,
            });
        }
        
        if has_more {
            buttons.push(InlineKeyboardButton {
                text: "Next ➡️".to_string(),
                callback_data: Some(format!("page_{}", page + 1)),
                url: None,
                switch_inline_query: None,
            });
        }
        
        if !buttons.is_empty() {
            self.rows.push(buttons);
        }
        
        self
    }
    
    /// Add main menu buttons
    pub fn add_main_menu(&mut self) -> &mut Self {
        self.rows.push(vec![
            InlineKeyboardButton {
                text: "📊 Status".to_string(),
                callback_data: Some("menu_status".to_string()),
                url: None,
                switch_inline_query: None,
            },
            InlineKeyboardButton {
                text: "💰 Profit".to_string(),
                callback_data: Some("menu_profit".to_string()),
                url: None,
                switch_inline_query: None,
            },
        ]);
        
        self.rows.push(vec![
            InlineKeyboardButton {
                text: "📈 Performance".to_string(),
                callback_data: Some("menu_performance".to_string()),
                url: None,
                switch_inline_query: None,
            },
            InlineKeyboardButton {
                text: "💵 Balance".to_string(),
                callback_data: Some("menu_balance".to_string()),
                url: None,
                switch_inline_query: None,
            },
        ]);
        
        self
    }
    
    /// Build keyboard
    pub fn build(&self) -> serde_json::Value {
        serde_json::json!({
            "inline_keyboard": self.rows
        })
    }
}

// ==================== Notification Templates ====================

/// Notification template manager
pub struct NotificationTemplateManager {
    templates: HashMap<String, String>,
}

impl NotificationTemplateManager {
    pub fn new() -> Self {
        let mut manager = Self {
            templates: HashMap::new(),
        };
        
        // Register default templates
        manager.register_defaults();
        
        manager
    }
    
    /// Register default templates
    fn register_defaults(&mut self) {
        self.templates.insert(
            "entry".to_string(),
            "🔵 **New Entry**\n\n\
             Pair: {pair}\n\
             Direction: {direction}\n\
             Rate: {open_rate}\n\
             Amount: {amount}\n\
             Stake: {stake_amount} {stake_currency}\n\
             {entry_tag}".to_string(),
        );
        
        self.templates.insert(
            "exit".to_string(),
            "🔴 **Exit**\n\n\
             Pair: {pair}\n\
             Profit: {profit} ({profit_pct}%)\n\
             Duration: {duration}\n\
             Exit Reason: {exit_reason}".to_string(),
        );
        
        self.templates.insert(
            "profit".to_string(),
            "💰 **Profit Summary**\n\n\
             Total Profit: {profit} {stake_currency}\n\
             Profit %: {profit_pct}%\n\
             Trade Count: {trade_count}\n\
             Win Rate: {win_rate}%".to_string(),
        );
        
        self.templates.insert(
            "status".to_string(),
            "📊 **Active Trades**\n\n\
             {trades}".to_string(),
        );
        
        self.templates.insert(
            "balance".to_string(),
            "💵 **Balance**\n\n\
             Total: {total} {stake_currency}\n\
             Available: {available} {stake_currency}\n\
             In Trade: {in_trade} {stake_currency}".to_string(),
        );
    }
    
    /// Register custom template
    pub fn register_template(&mut self, name: &str, template: String) {
        self.templates.insert(name.to_string(), template);
    }
    
    /// Render template
    pub fn render(&self, name: &str, variables: &HashMap<String, String>) -> String {
        if let Some(template) = self.templates.get(name) {
            let mut result = template.clone();
            
            for (key, value) in variables {
                result = result.replace(&format!("{{{}}}", key), value);
            }
            
            result
        } else {
            format!("Template '{}' not found", name)
        }
    }
    
    /// Get template names
    pub fn get_template_names(&self) -> Vec<String> {
        self.templates.keys().cloned().collect()
    }
}

// ==================== Rate Limiting ====================

/// Notification rate limiter
pub struct NotificationRateLimiter {
    pub limits: HashMap<String, RateLimit>,
    pub message_counts: HashMap<String, Vec<DateTime<Utc>>>,
}

/// Rate limit configuration
#[derive(Debug, Clone)]
pub struct RateLimit {
    pub max_messages: usize,
    pub window_seconds: i64,
}

impl NotificationRateLimiter {
    pub fn new() -> Self {
        Self {
            limits: HashMap::new(),
            message_counts: HashMap::new(),
        }
    }
    
    /// Set rate limit for a channel
    pub fn set_rate_limit(&mut self, channel: &str, max_messages: usize, window_seconds: i64) {
        self.limits.insert(channel.to_string(), RateLimit {
            max_messages,
            window_seconds,
        });
    }
    
    /// Check if message can be sent
    pub fn can_send(&mut self, channel: &str) -> bool {
        if let Some(limit) = self.limits.get(channel) {
            let now = Utc::now();
            let window_start = now - Duration::seconds(limit.window_seconds);
            
            let counts = self.message_counts.entry(channel.to_string()).or_insert_with(Vec::new);
            
            // Remove old messages outside window
            counts.retain(|&timestamp| timestamp > window_start);
            
            if counts.len() >= limit.max_messages {
                debug!("Rate limit exceeded for channel: {}", channel);
                false
            } else {
                counts.push(now);
                true
            }
        } else {
            // No limit configured
            true
        }
    }
    
    /// Get remaining messages in window
    pub fn get_remaining(&self, channel: &str) -> usize {
        if let Some(limit) = self.limits.get(channel) {
            let now = Utc::now();
            let window_start = now - Duration::seconds(limit.window_seconds);
            
            if let Some(counts) = self.message_counts.get(channel) {
                let active_count = counts.iter().filter(|&&t| t > window_start).count();
                limit.max_messages.saturating_sub(active_count)
            } else {
                limit.max_messages
            }
        } else {
            usize::MAX
        }
    }
    
    /// Reset rate limit for channel
    pub fn reset(&mut self, channel: &str) {
        self.message_counts.remove(channel);
    }
    
    /// Reset all rate limits
    pub fn reset_all(&mut self) {
        self.message_counts.clear();
    }
}

// ==================== Notification Grouping ====================

/// Notification group manager
pub struct NotificationGroupManager {
    pub groups: HashMap<String, NotificationGroup>,
    pub group_enabled: bool,
}

/// Notification group
#[derive(Debug, Clone)]
pub struct NotificationGroup {
    pub name: String,
    pub notifications: Vec<GroupedNotification>,
    pub max_size: usize,
    pub flush_interval_seconds: i64,
    pub last_flush: DateTime<Utc>,
}

/// Grouped notification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupedNotification {
    pub message_type: String,
    pub content: String,
    pub timestamp: DateTime<Utc>,
    pub priority: String,
}

impl NotificationGroupManager {
    pub fn new(group_enabled: bool) -> Self {
        Self {
            groups: HashMap::new(),
            group_enabled,
        }
    }
    
    /// Create notification group
    pub fn create_group(&mut self, name: &str, max_size: usize, flush_interval_seconds: i64) {
        self.groups.insert(name.to_string(), NotificationGroup {
            name: name.to_string(),
            notifications: Vec::new(),
            max_size,
            flush_interval_seconds,
            last_flush: Utc::now(),
        });
    }
    
    /// Add notification to group
    pub fn add_to_group(&mut self, group_name: &str, notification: GroupedNotification) {
        if let Some(group) = self.groups.get_mut(group_name) {
            group.notifications.push(notification);
            
            // Auto-flush if max size reached
            if group.notifications.len() >= group.max_size {
                info!("Auto-flushing group {} (max size reached)", group_name);
            }
        }
    }
    
    /// Check if group should be flushed
    pub fn should_flush(&self, group_name: &str) -> bool {
        if let Some(group) = self.groups.get(group_name) {
            let elapsed = Utc::now() - group.last_flush;
            elapsed.num_seconds() >= group.flush_interval_seconds || 
            group.notifications.len() >= group.max_size
        } else {
            false
        }
    }
    
    /// Flush group (get and clear notifications)
    pub fn flush_group(&mut self, group_name: &str) -> Option<Vec<GroupedNotification>> {
        if let Some(group) = self.groups.get_mut(group_name) {
            let notifications = group.notifications.clone();
            group.notifications.clear();
            group.last_flush = Utc::now();
            Some(notifications)
        } else {
            None
        }
    }
    
    /// Format grouped notifications
    pub fn format_grouped_notifications(
        &self,
        notifications: &[GroupedNotification],
    ) -> String {
        if notifications.is_empty() {
            return String::new();
        }
        
        let mut output = format!("📦 **Grouped Notifications ({})**\n\n", notifications.len());
        
        for (i, notification) in notifications.iter().enumerate() {
            output.push_str(&format!(
                "{}. [{}] {}\n",
                i + 1,
                notification.message_type,
                notification.content
            ));
        }
        
        output
    }
}

// ==================== Custom Notification Messages ====================

/// Custom message builder
pub struct CustomMessageBuilder;

impl CustomMessageBuilder {
    /// Build entry notification message
    pub fn build_entry_message(
        pair: &str,
        direction: &str,
        open_rate: f64,
        amount: f64,
        stake_amount: f64,
        stake_currency: &str,
        entry_tag: Option<&str>,
    ) -> String {
        let mut message = format!(
            "🔵 **New Entry**\n\n\
             Pair: {}\n\
             Direction: {}\n\
             Rate: {:.8}\n\
             Amount: {:.8}\n\
             Stake: {:.2} {}",
            pair, direction, open_rate, amount, stake_amount, stake_currency
        );
        
        if let Some(tag) = entry_tag {
            message.push_str(&format!("\nTag: {}", tag));
        }
        
        message
    }
    
    /// Build exit notification message
    pub fn build_exit_message(
        pair: &str,
        profit: f64,
        profit_pct: f64,
        duration: &str,
        exit_reason: &str,
    ) -> String {
        let emoji = if profit > 0.0 { "✅" } else { "❌" };
        
        format!(
            "{} **Exit**\n\n\
             Pair: {}\n\
             Profit: {:.2} ({:.2}%)\n\
             Duration: {}\n\
             Exit Reason: {}",
            emoji, pair, profit, profit_pct, duration, exit_reason
        )
    }
    
    /// Build profit summary message
    pub fn build_profit_message(
        total_profit: f64,
        profit_pct: f64,
        trade_count: usize,
        win_rate: f64,
        stake_currency: &str,
    ) -> String {
        format!(
            "💰 **Profit Summary**\n\n\
             Total Profit: {:.2} {}\n\
             Profit %: {:.2}%\n\
             Trade Count: {}\n\
             Win Rate: {:.1}%",
            total_profit, stake_currency, profit_pct, trade_count, win_rate
        )
    }
    
    /// Build status message
    pub fn build_status_message(trades: &[String]) -> String {
        if trades.is_empty() {
            return "📊 **No active trades**".to_string();
        }
        
        let mut message = format!("📊 **Active Trades ({})**\n\n", trades.len());
        
        for (i, trade) in trades.iter().enumerate() {
            message.push_str(&format!("{}. {}\n", i + 1, trade));
        }
        
        message
    }
    
    /// Build balance message
    pub fn build_balance_message(
        total: f64,
        available: f64,
        in_trade: f64,
        stake_currency: &str,
    ) -> String {
        format!(
            "💵 **Balance**\n\n\
             Total: {:.2} {}\n\
             Available: {:.2} {}\n\
             In Trade: {:.2} {}",
            total, stake_currency,
            available, stake_currency,
            in_trade, stake_currency
        )
    }
}
