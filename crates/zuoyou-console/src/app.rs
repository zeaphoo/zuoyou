//! Root of the zuoyou-console app.
//!
//! This file owns only the data model and top-level render dispatch:
//!
//! - [`Console`] state struct, including all UI data caches and dialog
//!   `InputState` entities.
//! - State enums [`Tab`], [`SubTab`], [`Screen`].
//! - [`LogEntry`] and the freqtrade-logs parser it's paired with.
//! - [`Console::new`] constructor (creates input states and restores a
//!   persisted session).
//! - [`Render`] impl that dispatches to per-screen view helpers.
//!
//! The heavy lifting lives in sibling files:
//! - `actions.rs`    — state-mutating / async / dialog methods
//! - `views_main.rs` — render helpers for Login / Dashboard / Agents / Trades
//! - `views_bot.rs`  — render helpers for Bot Detail screens

use gpui::{
    div, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled,
    Window,
};
use gpui_component::{input::InputState, v_flex, ActiveTheme, Root, TitleBar};

use crate::api::ApiClient;
use crate::models::{DashboardData, TradeRecord, TradingAgent, UserInfo};
use crate::session;

// NOTE: `impl Console { ... }` blocks live in sibling modules —
// `actions.rs`, `views_main.rs`, `views_bot.rs` — and are wired up by
// `main.rs`'s `mod` declarations. Rust allows multiple impl blocks for a
// type across files as long as they're in the same crate.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    Agents,
    Trades,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SubTab {
    Dashboard,
    Trading,
    Backtest,
    Charts,
    Logs,
    Settings,
}

pub enum Screen {
    Login,
    Main { tab: Tab },
    BotDetail { id: String, sub: SubTab },
}

#[derive(Clone)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: String,
    pub message: String,
}

/// Parse freqtrade's `/logs` payload into our flat `LogEntry` list.
///
/// Freqtrade returns `{ "logs": [[timestamp, lvl_num, lvl_name, msg], ...] }`.
pub(crate) fn parse_log_entries(json: &serde_json::Value) -> Vec<LogEntry> {
    let Some(arr) = json.get("logs").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|entry| {
            let row = entry.as_array()?;
            let timestamp = row.first().and_then(|v| v.as_str()).unwrap_or("").to_string();
            let level = row
                .get(2)
                .and_then(|v| v.as_str())
                .unwrap_or("INFO")
                .to_string();
            let message = row
                .get(3)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            Some(LogEntry {
                timestamp,
                level,
                message,
            })
        })
        .collect()
}

pub struct Console {
    pub api: ApiClient,
    pub screen: Screen,

    // Login state
    pub username: Entity<InputState>,
    pub password: Entity<InputState>,
    pub login_error: Option<SharedString>,
    pub logging_in: bool,

    // Create-agent form state (inputs persist across dialog open/close).
    pub new_name: Entity<InputState>,
    pub new_symbol: Entity<InputState>,
    pub new_directory: Entity<InputState>,
    pub new_description: Entity<InputState>,

    // Logged-in user
    pub user: Option<UserInfo>,

    // Data caches
    pub dashboard: Option<DashboardData>,
    pub agents: Vec<TradingAgent>,
    pub trades: Vec<TradeRecord>,

    // Bot-detail state
    pub logs: Vec<LogEntry>,
    pub logs_loading: bool,
    pub log_filter: Option<String>, // filter by log level, None = ALL

    pub bot_open_trades: Option<serde_json::Value>,
    pub bot_balance: Option<serde_json::Value>,
    pub bot_profit: Option<serde_json::Value>,
    pub bot_loading: bool,

    pub status: Option<SharedString>,
}

impl Console {
    pub fn new(api: ApiClient, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let username = cx.new(|cx| InputState::new(window, cx).placeholder("Username"));
        let password = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Password")
                .masked(true)
        });
        let new_name =
            cx.new(|cx| InputState::new(window, cx).placeholder("e.g. btc-scalper"));
        let new_symbol =
            cx.new(|cx| InputState::new(window, cx).placeholder("e.g. BTC/USDT"));
        let new_directory =
            cx.new(|cx| InputState::new(window, cx).placeholder("/path/to/agent"));
        let new_description =
            cx.new(|cx| InputState::new(window, cx).placeholder("Description (optional)"));

        // If we have a saved session for THIS backend, try to reuse it.
        let mut status: Option<SharedString> = None;
        if let Some(saved) = session::load() {
            if saved.backend == api.base_url() {
                api.set_token(Some(saved.token));
                status = Some("Restoring session…".into());
                let api2 = api.clone();
                cx.spawn(async move |this, cx| {
                    let res = api2.me().await;
                    let _ = this.update(cx, |this, cx| {
                        match res {
                            Ok(user) => {
                                this.user = Some(user);
                                this.screen = Screen::Main { tab: Tab::Dashboard };
                                this.status = None;
                                this.refresh_all(cx);
                            }
                            Err(_) => {
                                // Token invalid / expired / server unreachable.
                                this.api.set_token(None);
                                session::clear();
                                this.status = Some("Session expired, please sign in.".into());
                            }
                        }
                        cx.notify();
                    });
                })
                .detach();
            } else {
                // Saved session is for a different backend URL.
                session::clear();
            }
        }

        Self {
            api,
            screen: Screen::Login,
            username,
            password,
            new_name,
            new_symbol,
            new_directory,
            new_description,
            login_error: None,
            logging_in: false,
            user: None,
            dashboard: None,
            agents: vec![],
            trades: vec![],
            logs: vec![],
            logs_loading: false,
            log_filter: None,
            bot_open_trades: None,
            bot_balance: None,
            bot_profit: None,
            bot_loading: false,
            status,
        }
    }
}

impl Render for Console {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bg = cx.theme().background;
        let body = match self.screen {
            Screen::Login => {
                // Even on the login screen we want a proper title bar so the
                // window can be minimised / maximised / closed while logged
                // out.
                let title_bar = TitleBar::new()
                    .child(div().px_4().text_sm().child("Zuoyou Console"))
                    .into_any_element();
                let body = self.render_login_body(window, cx).into_any_element();
                v_flex()
                    .size_full()
                    .bg(bg)
                    .child(title_bar)
                    .child(div().flex_1().child(body))
                    .into_any_element()
            }
            Screen::Main { tab } => {
                let tab_bar = self.render_tab_bar(window, cx).into_any_element();
                let content = match tab {
                    Tab::Dashboard => self.render_dashboard(window, cx).into_any_element(),
                    Tab::Agents => self.render_agents(window, cx).into_any_element(),
                    Tab::Trades => self.render_trades(window, cx).into_any_element(),
                };
                let status_bar = self.render_status_bar(window, cx).into_any_element();
                v_flex()
                    .size_full()
                    .bg(bg)
                    .child(tab_bar)
                    .child(div().flex_1().child(content))
                    .child(status_bar)
                    .into_any_element()
            }
            Screen::BotDetail { ref id, sub } => {
                let id_owned = id.clone();
                let top = self
                    .render_bot_detail_top(&id_owned, sub, window, cx)
                    .into_any_element();
                let content = match sub {
                    SubTab::Logs => self
                        .render_logs_view(id_owned.clone(), window, cx)
                        .into_any_element(),
                    SubTab::Dashboard => self
                        .render_bot_dashboard_view(id_owned.clone(), window, cx)
                        .into_any_element(),
                    _ => self.render_subtab_placeholder(sub, cx).into_any_element(),
                };
                let status_bar = self.render_status_bar(window, cx).into_any_element();
                v_flex()
                    .size_full()
                    .bg(bg)
                    .child(top)
                    .child(div().flex_1().child(content))
                    .child(status_bar)
                    .into_any_element()
            }
        };

        // Root stores dialog / sheet / notification state, but the view
        // itself is responsible for splicing those overlay layers into its
        // element tree. Without these children, `window.open_dialog(...)`
        // updates state but nothing is drawn.
        div()
            .size_full()
            .child(body)
            .children(Root::render_dialog_layer(window, cx))
            .children(Root::render_sheet_layer(window, cx))
            .children(Root::render_notification_layer(window, cx))
    }
}
