/// Phase 3: Bot Notification System
/// Handles entry/exit notifications for the trading bot
use crate::persistence::models::Trade;
use crate::rpc::types::{RPCMessageType, RPCMessage};
use crate::rpc::manager::RPCManager;
use rust_decimal::Decimal;
use chrono::{DateTime, Utc};
use std::sync::Arc;
use tracing::info;

/// Bot notification sender - handles all trade notifications
pub struct BotNotifier {
    rpc_manager: Arc<RPCManager>,
}

impl BotNotifier {
    pub fn new(rpc_manager: Arc<RPCManager>) -> Self {
        Self { rpc_manager }
    }

    /// Send entry notification
    /// Mirrors FreqtradeBot._notify_enter()
    pub async fn notify_enter(
        &self,
        trade: &Trade,
        order_id: &str,
        order_type: &str,
        enter_price: Decimal,
        stake_amount: Decimal,
        sub_trade: bool,
    ) {
        let direction = if trade.is_short { "SHORT" } else { "LONG" };
        let sub_text = if sub_trade { " (position adjustment)" } else { "" };

        let msg = RPCMessage {
            msg_type: RPCMessageType::Entry,
            data: vec![
                ("trade_id".to_string(), trade.id.to_string()),
                ("pair".to_string(), trade.pair.clone()),
                ("direction".to_string(), direction.to_string()),
                ("open_rate".to_string(), enter_price.to_string()),
                ("stake_amount".to_string(), stake_amount.to_string()),
                ("stake_currency".to_string(), trade.fee_open_currency.clone().unwrap_or_default()),
                ("order_type".to_string(), order_type.to_string()),
                ("order_id".to_string(), order_id.to_string()),
                ("enter_tag".to_string(), trade.entry_tag.clone().unwrap_or_default()),
                ("sub_trade".to_string(), sub_trade.to_string()),
                ("leverage".to_string(), trade.leverage.to_string()),
                ("amount".to_string(), trade.amount.unwrap_or(Decimal::ZERO).to_string()),
                ("message".to_string(), format!(
                    "{} {} {} on {} @ {}{} | stake: {} | leverage: {}x",
                    direction, order_type, trade.pair, enter_price, trade.pair, sub_text,
                    stake_amount, trade.leverage
                )),
            ].into_iter().collect(),
        };

        self.rpc_manager.send(msg).await;

        info!(
            "📈 {} ENTRY: {} {} @ {} ({}{}) | Stake: {} | Leverage: {}x | Trade #{}",
            direction, direction, trade.pair, enter_price, order_type, sub_text,
            stake_amount, trade.leverage, trade.id
        );
    }

    /// Send exit notification
    /// Mirrors FreqtradeBot._notify_exit()
    pub async fn notify_exit(
        &self,
        trade: &Trade,
        order_id: &str,
        order_type: &str,
        exit_price: Decimal,
        exit_reason: &str,
        current_profit: Decimal,
        current_profit_abs: Decimal,
        sub_trade: bool,
        open_date: DateTime<Utc>,
    ) {
        let direction = if trade.is_short { "SHORT" } else { "LONG" };
        let profit_pct = current_profit * Decimal::from(100);
        let duration = trade.get_duration_minutes(Utc::now());

        let msg = RPCMessage {
            msg_type: RPCMessageType::Exit,
            data: vec![
                ("trade_id".to_string(), trade.id.to_string()),
                ("pair".to_string(), trade.pair.clone()),
                ("direction".to_string(), direction.to_string()),
                ("open_rate".to_string(), trade.open_rate.to_string()),
                ("close_rate".to_string(), exit_price.to_string()),
                ("profit_pct".to_string(), profit_pct.to_string()),
                ("profit_abs".to_string(), current_profit_abs.to_string()),
                ("stake_amount".to_string(), trade.stake_amount.to_string()),
                ("stake_currency".to_string(), trade.fee_open_currency.clone().unwrap_or_default()),
                ("order_type".to_string(), order_type.to_string()),
                ("order_id".to_string(), order_id.to_string()),
                ("exit_reason".to_string(), exit_reason.to_string()),
                ("sub_trade".to_string(), sub_trade.to_string()),
                ("duration".to_string(), duration.to_string()),
                ("open_date".to_string(), open_date.to_rfc3339()),
                ("leverage".to_string(), trade.leverage.to_string()),
                ("amount".to_string(), trade.amount.unwrap_or(Decimal::ZERO).to_string()),
                ("message".to_string(), format!(
                    "{} EXIT: {} {} @ {} | Profit: {}% ({}) | Reason: {} | Duration: {}m | Leverage: {}x",
                    direction, direction, trade.pair, exit_price, profit_pct, current_profit_abs,
                    exit_reason, duration, trade.leverage
                )),
            ].into_iter().collect(),
        };

        self.rpc_manager.send(msg).await;

        info!(
            "📉 {} EXIT: {} {} @ {} | Profit: {}% ({}) | Reason: {} | Duration: {}m | Trade #{}",
            direction, direction, trade.pair, exit_price, profit_pct, current_profit_abs,
            exit_reason, duration, trade.id
        );
    }

    /// Send entry cancel notification
    /// Mirrors FreqtradeBot._notify_enter_cancel()
    pub async fn notify_enter_cancel(
        &self,
        trade: &Trade,
        order_type: &str,
        reason: &str,
    ) {
        let direction = if trade.is_short { "SHORT" } else { "LONG" };

        let msg = RPCMessage {
            msg_type: RPCMessageType::EntryCancel,
            data: vec![
                ("trade_id".to_string(), trade.id.to_string()),
                ("pair".to_string(), trade.pair.clone()),
                ("direction".to_string(), direction.to_string()),
                ("order_type".to_string(), order_type.to_string()),
                ("reason".to_string(), reason.to_string()),
                ("message".to_string(), format!(
                    "{} entry order for {} cancelled - reason: {}",
                    direction, trade.pair, reason
                )),
            ].into_iter().collect(),
        };

        self.rpc_manager.send(msg).await;

        info!(
            "❌ {} ENTRY CANCELLED: {} {} - reason: {}",
            direction, direction, trade.pair, reason
        );
    }

    /// Send exit cancel notification
    /// Mirrors FreqtradeBot._notify_exit_cancel()
    pub async fn notify_exit_cancel(
        &self,
        trade: &Trade,
        order_type: &str,
        reason: &str,
    ) {
        let direction = if trade.is_short { "SHORT" } else { "LONG" };

        let msg = RPCMessage {
            msg_type: RPCMessageType::ExitCancel,
            data: vec![
                ("trade_id".to_string(), trade.id.to_string()),
                ("pair".to_string(), trade.pair.clone()),
                ("direction".to_string(), direction.to_string()),
                ("order_type".to_string(), order_type.to_string()),
                ("reason".to_string(), reason.to_string()),
                ("message".to_string(), format!(
                    "{} exit order for {} cancelled - reason: {}",
                    direction, trade.pair, reason
                )),
            ].into_iter().collect(),
        };

        self.rpc_manager.send(msg).await;

        info!(
            "❌ {} EXIT CANCELLED: {} {} - reason: {}",
            direction, direction, trade.pair, reason
        );
    }

    /// Send stoploss on exchange notification
    pub async fn notify_stoploss_on_exchange(
        &self,
        trade: &Trade,
        stoploss_price: Decimal,
        order_id: &str,
    ) {
        let direction = if trade.is_short { "SHORT" } else { "LONG" };

        let msg = RPCMessage {
            msg_type: RPCMessageType::StoplossOnExchange,
            data: vec![
                ("trade_id".to_string(), trade.id.to_string()),
                ("pair".to_string(), trade.pair.clone()),
                ("direction".to_string(), direction.to_string()),
                ("stoploss".to_string(), stoploss_price.to_string()),
                ("order_id".to_string(), order_id.to_string()),
                ("message".to_string(), format!(
                    "Stoploss on exchange set for {} at {}",
                    trade.pair, stoploss_price
                )),
            ].into_iter().collect(),
        };

        self.rpc_manager.send(msg).await;

        info!(
            "🛡️ STOPLOSS ON EXCHANGE: {} {} at {} | Order: {}",
            direction, trade.pair, stoploss_price, order_id
        );
    }

    /// Send warning notification
    pub async fn notify_warning(&self, message: &str) {
        let msg = RPCMessage {
            msg_type: RPCMessageType::Warning,
            data: vec![
                ("message".to_string(), message.to_string()),
            ].into_iter().collect(),
        };

        self.rpc_manager.send(msg).await;
    }

    /// Send startup notification
    pub async fn notify_startup(
        &self,
        strategy_name: &str,
        dry_run: bool,
        exchange_name: &str,
        max_open_trades: usize,
        stake_amount: &str,
        stake_currency: &str,
    ) {
        let mode = if dry_run { "DRY RUN" } else { "LIVE" };

        let msg = RPCMessage {
            msg_type: RPCMessageType::Startup,
            data: vec![
                ("strategy".to_string(), strategy_name.to_string()),
                ("mode".to_string(), mode.to_string()),
                ("exchange".to_string(), exchange_name.to_string()),
                ("max_open_trades".to_string(), max_open_trades.to_string()),
                ("stake_amount".to_string(), stake_amount.to_string()),
                ("stake_currency".to_string(), stake_currency.to_string()),
                ("message".to_string(), format!(
                    "ZuoyouTrade started - Strategy: {} | Mode: {} | Exchange: {} | Max trades: {} | Stake: {} {}",
                    strategy_name, mode, exchange_name, max_open_trades, stake_amount, stake_currency
                )),
            ].into_iter().collect(),
        };

        self.rpc_manager.send(msg).await;

        info!(
            "🚀 ZuoyouTrade started - Strategy: {} | Mode: {} | Exchange: {} | Max trades: {} | Stake: {} {}",
            strategy_name, mode, exchange_name, max_open_trades, stake_amount, stake_currency
        );
    }

    /// Send status notification
    pub async fn notify_status(
        &self,
        open_trades_count: usize,
        max_open_trades: usize,
        total_profit: Decimal,
    ) {
        let msg = RPCMessage {
            msg_type: RPCMessageType::Status,
            data: vec![
                ("open_trades".to_string(), open_trades_count.to_string()),
                ("max_open_trades".to_string(), max_open_trades.to_string()),
                ("total_profit".to_string(), total_profit.to_string()),
                ("message".to_string(), format!(
                    "Open trades: {}/{} | Total profit: {}",
                    open_trades_count, max_open_trades, total_profit
                )),
            ].into_iter().collect(),
        };

        self.rpc_manager.send(msg).await;
    }
}
