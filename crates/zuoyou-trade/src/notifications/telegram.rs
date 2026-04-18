/// Telegram Bot integration - mirrors freqtrade's telegram.py exactly
/// All commands, message formats, and notification types match 1:1
use crate::errors::Result;
use reqwest::Client;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use tracing::{debug, info, warn};

// ============================================================================
// Telegram API types
// ============================================================================

#[derive(Debug, Serialize)]
struct SendMessageRequest {
    chat_id: String,
    text: String,
    parse_mode: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct TelegramResponse {
    ok: bool,
    #[serde(default)]
    description: Option<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct UpdateResponse {
    ok: bool,
    result: Vec<Update>,
}

#[derive(Debug, Deserialize)]
struct Update {
    update_id: i64,
    message: Option<Message>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct Message {
    message_id: i64,
    chat: Chat,
    text: Option<String>,
    from: Option<User>,
}

#[derive(Debug, Deserialize)]
struct Chat {
    id: i64,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct User {
    id: i64,
    username: Option<String>,
}

// ============================================================================
// Telegram config
// ============================================================================

#[derive(Debug, Clone)]
pub struct TelegramConfig {
    pub token: String,
    pub chat_id: String,
    /// Allowed chat IDs (empty = allow all)
    pub allowed_chat_ids: Vec<String>,
    /// Notification settings per message type
    pub notification_settings: std::collections::HashMap<String, String>,
    pub reload: bool,
    pub balance_dust_level: f64,
}

// ============================================================================
// Message types - mirrors freqtrade's RPCMessageType
// ============================================================================

#[derive(Debug, Clone)]
pub enum TelegramMessage {
    Status(String),
    Warning(String),
    Entry {
        trade_id: i64,
        pair: String,
        direction: String,
        open_rate: Decimal,
        amount: Decimal,
        stake_amount: Decimal,
        stake_currency: String,
        fiat_currency: Option<String>,
        order_type: String,
        current_rate: Decimal,
        entry_tag: Option<String>,
        open_date: String,
        leverage: Option<Decimal>,
    },
    EntryFill {
        trade_id: i64,
        pair: String,
        direction: String,
        open_rate: Decimal,
        amount: Decimal,
        stake_amount: Decimal,
        stake_currency: String,
        open_date: String,
    },
    Exit {
        trade_id: i64,
        pair: String,
        direction: String,
        gain: String,
        limit: Decimal,
        amount: Decimal,
        order_type: String,
        open_rate: Decimal,
        current_rate: Decimal,
        profit_amount: Decimal,
        profit_ratio: Decimal,
        stake_currency: String,
        fiat_currency: Option<String>,
        exit_reason: String,
        open_date: String,
        close_date: String,
        stake_amount: Decimal,
        cumulative_profit: Decimal,
    },
    ExitFill {
        trade_id: i64,
        pair: String,
        profit_ratio: Decimal,
        profit_amount: Decimal,
        stake_currency: String,
        exit_reason: String,
    },
    ProtectionTrigger {
        pair: String,
        lock_end_time: String,
        reason: String,
        lock_side: String,
    },
}

// ============================================================================
// Telegram Bot
// ============================================================================

pub struct TelegramBot {
    config: TelegramConfig,
    client: Client,
    last_update_id: i64,
    /// Channel to receive messages to send
    msg_rx: mpsc::Receiver<TelegramMessage>,
    /// Channel for bot commands (to main bot)
    cmd_tx: mpsc::Sender<BotCommand>,
}

/// Commands that Telegram can send to the bot
#[derive(Debug)]
pub enum BotCommand {
    Start,
    Stop,
    StopEntry,
    Reload,
    ForceBuy { pair: String, price: Option<Decimal> },
    ForceSell { trade_id: Option<i64> },
    Whitelist,
    Blacklist { pair: Option<String> },
    BlacklistDelete { pair: String },
    Locks,
    UnlockPair { pair: String },
    Status,
    Profit,
    Balance,
    Performance,
    Daily { days: usize },
    Count,
    Logs { limit: usize },
    ShowConfig,
    Help,
}

impl TelegramBot {
    pub fn new(
        config: TelegramConfig,
        msg_rx: mpsc::Receiver<TelegramMessage>,
        cmd_tx: mpsc::Sender<BotCommand>,
    ) -> Self {
        Self {
            config,
            client: Client::new(),
            last_update_id: 0,
            msg_rx,
            cmd_tx,
        }
    }

    /// Run the bot loop: send queued messages and poll for commands
    pub async fn run(&mut self) {
        info!("Telegram bot started");
        loop {
            // Send any queued messages
            while let Ok(msg) = self.msg_rx.try_recv() {
                if let Err(e) = self.send_message_typed(&msg).await {
                    warn!("Failed to send Telegram message: {}", e);
                }
            }
            // Poll for incoming commands
            if let Err(e) = self.poll_updates().await {
                debug!("Telegram poll error: {}", e);
            }
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        }
    }

    /// Poll for new updates from Telegram
    async fn poll_updates(&mut self) -> Result<()> {
        let url = format!(
            "https://api.telegram.org/bot{}/getUpdates?offset={}&timeout=10",
            self.config.token,
            self.last_update_id + 1
        );
        let resp = self.client.get(&url).send().await
            .map_err(|e| crate::errors::ZuoyouError::Network(e.to_string()))?;
        let updates: UpdateResponse = resp.json().await
            .map_err(|e| crate::errors::ZuoyouError::Internal(e.to_string()))?;

        for update in updates.result {
            self.last_update_id = update.update_id;
            if let Some(msg) = update.message {
                self.handle_message(msg).await;
            }
        }
        Ok(())
    }

    /// Handle an incoming Telegram message
    async fn handle_message(&self, msg: Message) {
        let chat_id = msg.chat.id.to_string();

        // Authorization check
        if !self.config.allowed_chat_ids.is_empty()
            && !self.config.allowed_chat_ids.contains(&chat_id)
        {
            warn!("Unauthorized message from chat_id {}", chat_id);
            let _ = self.send_text(&chat_id, "Unauthorized").await;
            return;
        }

        let text = match msg.text {
            Some(t) => t,
            None => return,
        };

        debug!("Received Telegram command: {}", text);

        // Parse command
        let cmd = self.parse_command(&text);
        if let Some(cmd) = cmd {
            let _ = self.cmd_tx.send(cmd).await;
        } else {
            let _ = self.send_text(&chat_id, "Unknown command. Use /help for available commands.").await;
        }
    }

    /// Parse a text message into a BotCommand
    fn parse_command(&self, text: &str) -> Option<BotCommand> {
        let parts: Vec<&str> = text.split_whitespace().collect();
        let cmd = parts.first()?.to_lowercase();
        let cmd = cmd.trim_start_matches('/');

        match cmd {
            "start"        => Some(BotCommand::Start),
            "stop"         => Some(BotCommand::Stop),
            "stopentry" | "stopbuy" => Some(BotCommand::StopEntry),
            "reload_config" | "reload" => Some(BotCommand::Reload),
            "status"       => Some(BotCommand::Status),
            "profit"       => Some(BotCommand::Profit),
            "balance"      => Some(BotCommand::Balance),
            "performance"  => Some(BotCommand::Performance),
            "daily"        => {
                let days = parts.get(1).and_then(|d| d.parse().ok()).unwrap_or(7);
                Some(BotCommand::Daily { days })
            }
            "count"        => Some(BotCommand::Count),
            "whitelist"    => Some(BotCommand::Whitelist),
            "blacklist"    => {
                let pair = parts.get(1).map(|s| s.to_string());
                Some(BotCommand::Blacklist { pair })
            }
            "bl_delete" | "blacklist_delete" => {
                let pair = parts.get(1)?.to_string();
                Some(BotCommand::BlacklistDelete { pair })
            }
            "locks"        => Some(BotCommand::Locks),
            "unlock"       => {
                let pair = parts.get(1)?.to_string();
                Some(BotCommand::UnlockPair { pair })
            }
            "forcebuy" | "forcelong" => {
                let pair = parts.get(1)?.to_string();
                let price = parts.get(2).and_then(|p| p.parse().ok()).and_then(Decimal::from_f64_retain);
                Some(BotCommand::ForceBuy { pair, price })
            }
            "forcesell" | "forceexit" => {
                let trade_id = parts.get(1).and_then(|id| id.parse().ok());
                Some(BotCommand::ForceSell { trade_id })
            }
            "logs"         => {
                let limit = parts.get(1).and_then(|l| l.parse().ok()).unwrap_or(10);
                Some(BotCommand::Logs { limit })
            }
            "show_config"  => Some(BotCommand::ShowConfig),
            "help"         => Some(BotCommand::Help),
            _ => None,
        }
    }

    // ============================================================================
    // Message formatters - mirrors freqtrade's message format exactly
    // ============================================================================

    async fn send_message_typed(&self, msg: &TelegramMessage) -> Result<()> {
        let text = self.format_message(msg);
        self.send_text(&self.config.chat_id, &text).await
    }

    fn format_message(&self, msg: &TelegramMessage) -> String {
        match msg {
            TelegramMessage::Status(s) => format!("*Status:* {}", s),
            TelegramMessage::Warning(s) => format!("⚠️ *Warning:* {}", s),

            TelegramMessage::Entry {
                trade_id, pair, direction, open_rate, amount,
                stake_amount, stake_currency, order_type,
                current_rate, entry_tag, open_date, leverage, ..
            } => {
                let emoji = if direction == "long" { "📈" } else { "📉" };
                let tag = entry_tag.as_deref().map(|t| format!("\n*Entry Tag:* `{}`", t)).unwrap_or_default();
                let lev = leverage.map(|l| format!("\n*Leverage:* `{}`", l)).unwrap_or_default();
                format!(
                    "{emoji} *{direction}* Trade #{trade_id} opened: *{pair}*\n\
                     *Open Rate:* `{open_rate:.8}`\n\
                     *Amount:* `{amount:.8}`\n\
                     *Stake Amount:* `{stake_amount:.4} {stake_currency}`\n\
                     *Order Type:* `{order_type}`\n\
                     *Current Rate:* `{current_rate:.8}`\n\
                     *Open Date:* `{open_date}`{tag}{lev}",
                    emoji = emoji, direction = direction, trade_id = trade_id,
                    pair = pair, open_rate = open_rate, amount = amount,
                    stake_amount = stake_amount, stake_currency = stake_currency,
                    order_type = order_type, current_rate = current_rate,
                    open_date = open_date, tag = tag, lev = lev,
                )
            }

            TelegramMessage::Exit {
                trade_id, pair, direction, gain: _, limit: _, amount,
                open_rate, current_rate, profit_amount, profit_ratio,
                stake_currency, exit_reason, open_date, close_date,
                stake_amount, cumulative_profit, ..
            } => {
                let emoji = if profit_ratio >= &Decimal::ZERO { "✅" } else { "❌" };
                let profit_pct = profit_ratio * Decimal::from(100);
                format!(
                    "{emoji} *{direction}* Trade #{trade_id} closed: *{pair}*\n\
                     *Profit:* `{profit_pct:.2}%` (`{profit_amount:.4} {stake_currency}`)\n\
                     *Open Rate:* `{open_rate:.8}`\n\
                     *Close Rate:* `{current_rate:.8}`\n\
                     *Amount:* `{amount:.8}`\n\
                     *Stake Amount:* `{stake_amount:.4} {stake_currency}`\n\
                     *Exit Reason:* `{exit_reason}`\n\
                     *Open Date:* `{open_date}`\n\
                     *Close Date:* `{close_date}`\n\
                     *Cumulative Profit:* `{cumulative_profit:.4} {stake_currency}`",
                    emoji = emoji, direction = direction, trade_id = trade_id,
                    pair = pair, profit_pct = profit_pct, profit_amount = profit_amount,
                    stake_currency = stake_currency, open_rate = open_rate,
                    current_rate = current_rate, amount = amount,
                    stake_amount = stake_amount, exit_reason = exit_reason,
                    open_date = open_date, close_date = close_date,
                    cumulative_profit = cumulative_profit,
                )
            }

            TelegramMessage::ProtectionTrigger { pair, lock_end_time, reason, lock_side } => {
                format!(
                    "🛡 *Protection triggered*\n\
                     *Pair:* `{pair}`\n\
                     *Side:* `{lock_side}`\n\
                     *Reason:* `{reason}`\n\
                     *Locked until:* `{lock_end_time}`",
                    pair = pair, lock_side = lock_side, reason = reason, lock_end_time = lock_end_time,
                )
            }

            TelegramMessage::EntryFill { trade_id, pair, direction, open_rate, amount, stake_amount, stake_currency, open_date } => {
                format!(
                    "✅ *{direction}* Trade #{trade_id} entry filled: *{pair}*\n\
                     *Fill Rate:* `{open_rate:.8}`\n\
                     *Amount:* `{amount:.8}`\n\
                     *Stake:* `{stake_amount:.4} {stake_currency}`\n\
                     *Date:* `{open_date}`",
                    direction = direction, trade_id = trade_id, pair = pair,
                    open_rate = open_rate, amount = amount,
                    stake_amount = stake_amount, stake_currency = stake_currency,
                    open_date = open_date,
                )
            }

            TelegramMessage::ExitFill { trade_id, pair, profit_ratio, profit_amount, stake_currency, exit_reason } => {
                let emoji = if profit_ratio >= &Decimal::ZERO { "✅" } else { "❌" };
                let profit_pct = profit_ratio * Decimal::from(100);
                format!(
                    "{emoji} Trade #{trade_id} exit filled: *{pair}*\n\
                     *Profit:* `{profit_pct:.2}%` (`{profit_amount:.4} {stake_currency}`)\n\
                     *Reason:* `{exit_reason}`",
                    emoji = emoji, trade_id = trade_id, pair = pair,
                    profit_pct = profit_pct, profit_amount = profit_amount,
                    stake_currency = stake_currency, exit_reason = exit_reason,
                )
            }
        }
    }

    /// Send a plain text message to a chat
    async fn send_text(&self, chat_id: &str, text: &str) -> Result<()> {
        let url = format!("https://api.telegram.org/bot{}/sendMessage", self.config.token);
        let body = SendMessageRequest {
            chat_id: chat_id.to_string(),
            text: text.to_string(),
            parse_mode: "Markdown".to_string(),
            reply_markup: None,
        };
        let resp = self.client.post(&url).json(&body).send().await
            .map_err(|e| crate::errors::ZuoyouError::Network(e.to_string()))?;
        let result: TelegramResponse = resp.json().await
            .map_err(|e| crate::errors::ZuoyouError::Internal(e.to_string()))?;
        if !result.ok {
            warn!("Telegram API error: {:?}", result.description);
        }
        Ok(())
    }
}

// ============================================================================
// Telegram sender handle (used by the rest of the bot)
// ============================================================================

#[derive(Clone)]
pub struct TelegramSender {
    tx: mpsc::Sender<TelegramMessage>,
}

impl TelegramSender {
    pub fn new(tx: mpsc::Sender<TelegramMessage>) -> Self {
        Self { tx }
    }

    pub async fn send(&self, msg: TelegramMessage) {
        if let Err(e) = self.tx.send(msg).await {
            warn!("Failed to queue Telegram message: {}", e);
        }
    }

    pub async fn send_status(&self, text: impl Into<String>) {
        self.send(TelegramMessage::Status(text.into())).await;
    }

    pub async fn send_warning(&self, text: impl Into<String>) {
        self.send(TelegramMessage::Warning(text.into())).await;
    }
}
