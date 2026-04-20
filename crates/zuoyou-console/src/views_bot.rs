//! Rendering for the BotDetail screen — its shared top bar, sub-tab
//! placeholders, Dashboard sub-view, and Logs sub-view.

use gpui::{
    div, px, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    h_flex, v_flex, ActiveTheme, Sizable, TitleBar,
};

use crate::app::{Console, LogEntry, SubTab};

impl Console {
    pub(crate) fn render_bot_detail_top(
        &self,
        id: &str,
        current: SubTab,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let agent = self.agents.iter().find(|a| a.id == id);
        let title = match agent {
            Some(a) => format!("{} · {}", a.name, a.symbol),
            None => format!("Agent {id}"),
        };

        let sub_btn = |label: &'static str, s: SubTab, id: &'static str| {
            let mut b = Button::new(id).label(label).small();
            if current == s {
                b = b.primary();
            }
            b.on_click(cx.listener(move |this, _, _, cx| this.switch_sub_tab(s, cx)))
        };

        TitleBar::new().child(
            h_flex()
                .w_full()
                .px_4()
                .gap_2()
                .child(
                    Button::new("back-to-agents")
                        .label("← Back")
                        .small()
                        .on_click(cx.listener(|this, _, _, cx| this.back_to_main(cx))),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.foreground)
                        .child(SharedString::from(title)),
                )
                .child(div().flex_1())
                .child(sub_btn("Dashboard", SubTab::Dashboard, "sub-dash"))
                .child(sub_btn("Trade", SubTab::Trading, "sub-trade"))
                .child(sub_btn("Backtest", SubTab::Backtest, "sub-bt"))
                .child(sub_btn("Charts", SubTab::Charts, "sub-charts"))
                .child(sub_btn("Logs", SubTab::Logs, "sub-logs"))
                .child(sub_btn("Settings", SubTab::Settings, "sub-set")),
        )
    }

    pub(crate) fn render_subtab_placeholder(
        &self,
        sub: SubTab,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let name = match sub {
            SubTab::Dashboard => "Dashboard",
            SubTab::Trading => "Trading",
            SubTab::Backtest => "Backtesting",
            SubTab::Charts => "Charts",
            SubTab::Logs => "Logs",
            SubTab::Settings => "Settings",
        };
        v_flex()
            .p_6()
            .gap_2()
            .size_full()
            .child(
                div()
                    .text_lg()
                    .text_color(theme.foreground)
                    .child(SharedString::from(name.to_string())),
            )
            .child(
                div()
                    .text_color(theme.muted_foreground)
                    .child("Coming soon."),
            )
    }

    pub(crate) fn render_bot_dashboard_view(
        &self,
        agent_id: String,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();

        let id_refresh = agent_id.clone();
        let header = h_flex()
            .w_full()
            .px_4()
            .py_2()
            .gap_2()
            .items_center()
            .border_b_1()
            .border_color(theme.border)
            .child(
                div()
                    .text_sm()
                    .text_color(theme.foreground)
                    .child(if self.bot_loading {
                        "Dashboard · loading…"
                    } else {
                        "Dashboard"
                    }),
            )
            .child(div().flex_1())
            .child(
                Button::new("bot-dash-refresh")
                    .label("Refresh")
                    .small()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.refresh_bot_dashboard(id_refresh.clone(), cx)
                    })),
            );

        // ---- Summary cards ----
        let summary_card = |title: &'static str, value: SharedString, sub: Option<SharedString>| {
            let mut c = v_flex()
                .p_4()
                .gap_1()
                .min_w(px(200.))
                .rounded_md()
                .border_1()
                .border_color(theme.border)
                .bg(theme.secondary)
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(title),
                )
                .child(div().text_xl().text_color(theme.foreground).child(value));
            if let Some(s) = sub {
                c = c.child(div().text_xs().text_color(theme.muted_foreground).child(s));
            }
            c
        };

        // Extract values from the JSON responses.
        let profit_pct = self
            .bot_profit
            .as_ref()
            .and_then(|v| v.get("profit_closed_percent"))
            .and_then(|x| x.as_f64());
        let profit_abs = self
            .bot_profit
            .as_ref()
            .and_then(|v| v.get("profit_closed_coin"))
            .and_then(|x| x.as_f64());
        let profit_trade_count = self
            .bot_profit
            .as_ref()
            .and_then(|v| v.get("trade_count"))
            .and_then(|x| x.as_i64());
        let winning = self
            .bot_profit
            .as_ref()
            .and_then(|v| v.get("winning_trades"))
            .and_then(|x| x.as_i64());
        let losing = self
            .bot_profit
            .as_ref()
            .and_then(|v| v.get("losing_trades"))
            .and_then(|x| x.as_i64());

        let balance_total = self
            .bot_balance
            .as_ref()
            .and_then(|v| v.get("total"))
            .and_then(|x| x.as_f64());
        let balance_stake = self
            .bot_balance
            .as_ref()
            .and_then(|v| v.get("stake"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();

        let open_trades = self
            .bot_open_trades
            .as_ref()
            .and_then(|v| v.as_array())
            .map(|a| a.as_slice())
            .unwrap_or(&[]);

        let profit_value: SharedString = match (profit_abs, profit_pct) {
            (Some(abs), Some(pct)) => format!("{abs:+.4} ({pct:+.2}%)").into(),
            (Some(abs), None) => format!("{abs:+.4}").into(),
            _ => "—".into(),
        };
        let balance_value: SharedString = match balance_total {
            Some(v) => format!("{v:.4} {balance_stake}").into(),
            None => "—".into(),
        };
        let trades_value: SharedString = format!(
            "{} open · {} closed",
            open_trades.len(),
            profit_trade_count.unwrap_or(0)
        )
        .into();

        let cards_row = h_flex()
            .w_full()
            .flex_wrap()
            .gap_4()
            .child(summary_card(
                "Cumulative Profit",
                profit_value,
                match (winning, losing) {
                    (Some(w), Some(l)) => Some(format!("{w} wins / {l} losses").into()),
                    _ => None,
                },
            ))
            .child(summary_card("Trades", trades_value, None))
            .child(summary_card("Wallet", balance_value, None));

        // ---- Open trades table ----
        let mut trades_section = v_flex().gap_2();
        trades_section = trades_section.child(
            div()
                .text_sm()
                .text_color(theme.foreground)
                .child(SharedString::from(format!(
                    "Open Trades ({})",
                    open_trades.len()
                ))),
        );

        if open_trades.is_empty() {
            trades_section = trades_section.child(
                div()
                    .py_4()
                    .text_color(theme.muted_foreground)
                    .text_sm()
                    .child(if self.bot_loading {
                        "Loading…"
                    } else {
                        "No open trades."
                    }),
            );
        } else {
            let th = |label: &'static str, w: f32| {
                div()
                    .w(px(w))
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(label)
            };
            trades_section = trades_section.child(
                h_flex()
                    .w_full()
                    .px_2()
                    .py_1()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(th("Pair", 140.))
                    .child(th("Open Rate", 120.))
                    .child(th("Current", 120.))
                    .child(th("P&L", 160.))
                    .child(th("Opened", 180.))
                    .child(
                        div()
                            .flex_1()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child("Strategy"),
                    ),
            );
            for t in open_trades {
                let pair = t
                    .get("pair")
                    .and_then(|v| v.as_str())
                    .unwrap_or("?")
                    .to_string();
                let open_rate = t
                    .get("open_rate")
                    .and_then(|v| v.as_f64())
                    .map(|v| format!("{v:.6}"))
                    .unwrap_or_else(|| "-".into());
                let current_rate = t
                    .get("current_rate")
                    .and_then(|v| v.as_f64())
                    .map(|v| format!("{v:.6}"))
                    .unwrap_or_else(|| "-".into());
                let pnl_abs = t.get("profit_abs").and_then(|v| v.as_f64());
                let pnl_pct = t.get("profit_pct").and_then(|v| v.as_f64());
                let pnl_str = match (pnl_abs, pnl_pct) {
                    (Some(a), Some(p)) => format!("{a:+.4} ({p:+.2}%)"),
                    (Some(a), None) => format!("{a:+.4}"),
                    _ => "-".into(),
                };
                let pnl_color = match pnl_abs {
                    Some(v) if v > 0.0 => gpui::rgb(0x22C55E).into(),
                    Some(v) if v < 0.0 => gpui::rgb(0xEF4444).into(),
                    _ => theme.foreground,
                };
                let opened = t
                    .get("open_date")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .replace('T', " ")
                    .split('.')
                    .next()
                    .unwrap_or("")
                    .to_string();
                let strategy = t
                    .get("strategy")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                let row = h_flex()
                    .w_full()
                    .px_2()
                    .py_1()
                    .text_sm()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .w(px(140.))
                            .text_color(theme.foreground)
                            .child(SharedString::from(pair)),
                    )
                    .child(
                        div()
                            .w(px(120.))
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(open_rate)),
                    )
                    .child(
                        div()
                            .w(px(120.))
                            .text_color(theme.foreground)
                            .child(SharedString::from(current_rate)),
                    )
                    .child(
                        div()
                            .w(px(160.))
                            .text_color(pnl_color)
                            .child(SharedString::from(pnl_str)),
                    )
                    .child(
                        div()
                            .w(px(180.))
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(opened)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(strategy)),
                    );
                trades_section = trades_section.child(row);
            }
        }

        let body = v_flex()
            .id("bot-dash-scroll")
            .size_full()
            .p_4()
            .gap_6()
            .overflow_y_scroll()
            .child(cards_row)
            .child(trades_section);

        v_flex().size_full().child(header).child(body)
    }

    pub(crate) fn render_logs_view(
        &self,
        agent_id: String,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();

        // Header row: title, filter buttons, refresh.
        let level_filter = |label: &'static str, level: Option<&'static str>, id: &'static str| {
            let current_matches = match (level, self.log_filter.as_deref()) {
                (None, None) => true,
                (Some(l), Some(f)) => l == f,
                _ => false,
            };
            let mut b = Button::new(id).label(label).small();
            if current_matches {
                b = b.primary();
            }
            let level_owned = level.map(|s| s.to_string());
            b.on_click(cx.listener(move |this, _, _, cx| {
                this.set_log_filter(level_owned.clone(), cx)
            }))
        };

        let id_refresh = agent_id.clone();
        let total = self.logs.len();
        let filtered: Vec<&LogEntry> = self
            .logs
            .iter()
            .filter(|e| {
                self.log_filter
                    .as_deref()
                    .map(|f| e.level.eq_ignore_ascii_case(f))
                    .unwrap_or(true)
            })
            .collect();
        let shown = filtered.len();

        let header = h_flex()
            .w_full()
            .px_4()
            .py_2()
            .gap_2()
            .items_center()
            .border_b_1()
            .border_color(theme.border)
            .child(
                div()
                    .text_sm()
                    .text_color(theme.foreground)
                    .child(SharedString::from(format!(
                        "Logs · {shown}/{total}{}",
                        if self.logs_loading { " · loading…" } else { "" }
                    ))),
            )
            .child(div().flex_1())
            .child(level_filter("All", None, "lf-all"))
            .child(level_filter("INFO", Some("INFO"), "lf-info"))
            .child(level_filter("WARN", Some("WARNING"), "lf-warn"))
            .child(level_filter("ERROR", Some("ERROR"), "lf-err"))
            .child(
                Button::new("logs-refresh")
                    .label("Refresh")
                    .small()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.refresh_logs(id_refresh.clone(), cx)
                    })),
            );

        let mut body = v_flex()
            .id("logs-scroll")
            .size_full()
            .p_3()
            .gap_0()
            .overflow_y_scroll();

        if filtered.is_empty() {
            body = body.child(
                div()
                    .py_8()
                    .text_color(theme.muted_foreground)
                    .child(if self.logs_loading {
                        "Loading logs…"
                    } else {
                        "No log entries."
                    }),
            );
        } else {
            for entry in filtered {
                let lvl_color = match entry.level.as_str() {
                    "ERROR" | "CRITICAL" => gpui::rgb(0xEF4444).into(),
                    "WARNING" => gpui::rgb(0xEAB308).into(),
                    "INFO" => gpui::rgb(0x60A5FA).into(),
                    _ => theme.muted_foreground,
                };
                let ts_short = entry
                    .timestamp
                    .split_once('T')
                    .map(|(_, t)| t.split('.').next().unwrap_or(t))
                    .unwrap_or(entry.timestamp.as_str())
                    .to_string();
                let row = h_flex()
                    .w_full()
                    .gap_2()
                    .text_xs()
                    .child(
                        div()
                            .w(px(80.))
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(ts_short)),
                    )
                    .child(
                        div()
                            .w(px(64.))
                            .text_color(lvl_color)
                            .child(SharedString::from(entry.level.clone())),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_color(theme.foreground)
                            .child(SharedString::from(entry.message.clone())),
                    );
                body = body.child(row);
            }
        }

        v_flex().size_full().child(header).child(body)
    }
}
