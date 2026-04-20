//! Rendering for the remaining Bot-Detail sub-tabs: Trading, Backtest,
//! Charts, Settings. Kept in a separate file so `views_bot.rs` stays
//! focused on Dashboard + Logs and nobody needs to scroll past 1000 lines.

use gpui::{
    div, px, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    h_flex,
    input::Input,
    v_flex, ActiveTheme, Sizable,
};

use crate::app::Console;

/// Small coloured stat card used by both Trading and Backtest views.
fn stat_card(
    theme: &gpui_component::Theme,
    title: &'static str,
    value: SharedString,
    accent: Option<gpui::Rgba>,
) -> impl IntoElement {
    let value_color = accent
        .map(Into::into)
        .unwrap_or(theme.foreground);
    v_flex()
        .p_4()
        .gap_1()
        .min_w(px(180.))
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
        .child(div().text_xl().text_color(value_color).child(value))
}

impl Console {
    // ---------- Trading ----------

    pub(crate) fn render_trading_view(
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
                    .child(if self.trading_loading {
                        "Trading · loading…"
                    } else {
                        "Trading"
                    }),
            )
            .child(div().flex_1())
            .child(
                Button::new("trading-refresh")
                    .label("Refresh")
                    .small()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.refresh_trading(id_refresh.clone(), cx)
                    })),
            );

        // Pull summary numbers off the cached JSON blobs.
        let open_trades = self
            .bot_open_trades
            .as_ref()
            .and_then(|v| v.as_array())
            .map(|a| a.as_slice())
            .unwrap_or(&[]);

        let closed_arr: &[serde_json::Value] = self
            .bot_closed_trades
            .as_ref()
            .and_then(|v| v.get("trades"))
            .and_then(|v| v.as_array())
            .map(|a| a.as_slice())
            .unwrap_or(&[]);

        let stake_currency = self
            .bot_show_config
            .as_ref()
            .and_then(|v| v.get("stake_currency"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let bot_state = self
            .bot_show_config
            .as_ref()
            .and_then(|v| v.get("state"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let balance_total = self
            .bot_balance
            .as_ref()
            .and_then(|v| v.get("total"))
            .and_then(|v| v.as_f64());
        let profit_abs = self
            .bot_profit
            .as_ref()
            .and_then(|v| v.get("profit_closed_coin"))
            .and_then(|v| v.as_f64());
        let win_ratio = {
            let wins = self
                .bot_profit
                .as_ref()
                .and_then(|v| v.get("winning_trades"))
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            let losses = self
                .bot_profit
                .as_ref()
                .and_then(|v| v.get("losing_trades"))
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            if wins + losses > 0 {
                Some(wins as f64 / (wins + losses) as f64 * 100.0)
            } else {
                None
            }
        };

        let stats_row = h_flex()
            .w_full()
            .gap_3()
            .flex_wrap()
            .child(stat_card(
                theme,
                "Balance",
                match balance_total {
                    Some(v) => format!("{v:.2} {stake_currency}").into(),
                    None => "—".into(),
                },
                None,
            ))
            .child(stat_card(
                theme,
                "Total Profit",
                match profit_abs {
                    Some(v) => format!("{v:+.4} {stake_currency}").into(),
                    None => "—".into(),
                },
                match profit_abs {
                    Some(v) if v > 0.0 => Some(gpui::rgb(0x22C55E).into()),
                    Some(v) if v < 0.0 => Some(gpui::rgb(0xEF4444).into()),
                    _ => None,
                },
            ))
            .child(stat_card(
                theme,
                "Win Rate",
                match win_ratio {
                    Some(v) => format!("{v:.1}%").into(),
                    None => "—".into(),
                },
                None,
            ))
            .child(stat_card(
                theme,
                "Open / Closed",
                format!("{} / {}", open_trades.len(), closed_arr.len()).into(),
                None,
            ))
            .child(stat_card(
                theme,
                "Bot State",
                SharedString::from(if bot_state.is_empty() {
                    "—".into()
                } else {
                    bot_state.clone()
                }),
                None,
            ));

        // ---- Open trades table with Force-Exit action ----
        let th = |label: &'static str, w: f32| {
            div()
                .w(px(w))
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(label)
        };

        let mut open_section = v_flex().gap_2().child(
            div()
                .text_sm()
                .text_color(theme.foreground)
                .child(SharedString::from(format!(
                    "Open Trades ({})",
                    open_trades.len()
                ))),
        );
        if open_trades.is_empty() {
            open_section = open_section.child(
                div()
                    .py_3()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child("No open trades."),
            );
        } else {
            open_section = open_section.child(
                h_flex()
                    .w_full()
                    .px_2()
                    .py_1()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(th("#", 60.))
                    .child(th("Pair", 140.))
                    .child(th("Open Rate", 120.))
                    .child(th("Current", 120.))
                    .child(th("P&L", 160.))
                    .child(th("Opened", 170.))
                    .child(
                        div()
                            .flex_1()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child("Action"),
                    ),
            );

            for t in open_trades {
                let trade_id = t
                    .get("trade_id")
                    .and_then(|v| v.as_i64())
                    .map(|v| v.to_string())
                    .unwrap_or_default();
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

                let agent_for_btn = agent_id.clone();
                let tid_for_btn = trade_id.clone();

                let row = h_flex()
                    .w_full()
                    .px_2()
                    .py_1()
                    .text_sm()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .w(px(60.))
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(trade_id.clone())),
                    )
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
                            .w(px(170.))
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(opened)),
                    )
                    .child(
                        div().flex_1().child(
                            Button::new(SharedString::from(format!("fx-{trade_id}")))
                                .label("Force Exit")
                                .small()
                                .danger()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.force_exit_trade(
                                        agent_for_btn.clone(),
                                        tid_for_btn.clone(),
                                        cx,
                                    )
                                })),
                        ),
                    );
                open_section = open_section.child(row);
            }
        }

        // ---- Closed trades table (read-only) ----
        let mut closed_section = v_flex().gap_2().child(
            div()
                .text_sm()
                .text_color(theme.foreground)
                .child(SharedString::from(format!(
                    "Closed Trades ({})",
                    closed_arr.len()
                ))),
        );
        if closed_arr.is_empty() {
            closed_section = closed_section.child(
                div()
                    .py_3()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child("No closed trades."),
            );
        } else {
            closed_section = closed_section.child(
                h_flex()
                    .w_full()
                    .px_2()
                    .py_1()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(th("#", 60.))
                    .child(th("Pair", 140.))
                    .child(th("P&L", 160.))
                    .child(th("Close Reason", 180.))
                    .child(
                        div()
                            .flex_1()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child("Closed"),
                    ),
            );
            for t in closed_arr {
                let trade_id = t
                    .get("trade_id")
                    .and_then(|v| v.as_i64())
                    .map(|v| v.to_string())
                    .unwrap_or_default();
                let pair = t
                    .get("pair")
                    .and_then(|v| v.as_str())
                    .unwrap_or("?")
                    .to_string();
                let pnl_abs = t.get("profit_abs").and_then(|v| v.as_f64());
                let pnl_pct = t.get("profit_ratio").and_then(|v| v.as_f64());
                let pnl_str = match (pnl_abs, pnl_pct) {
                    (Some(a), Some(p)) => format!("{a:+.4} ({:+.2}%)", p * 100.0),
                    _ => "-".into(),
                };
                let pnl_color = match pnl_abs {
                    Some(v) if v > 0.0 => gpui::rgb(0x22C55E).into(),
                    Some(v) if v < 0.0 => gpui::rgb(0xEF4444).into(),
                    _ => theme.foreground,
                };
                let reason = t
                    .get("exit_reason")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let closed = t
                    .get("close_date")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .replace('T', " ")
                    .split('.')
                    .next()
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
                            .w(px(60.))
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(trade_id)),
                    )
                    .child(
                        div()
                            .w(px(140.))
                            .text_color(theme.foreground)
                            .child(SharedString::from(pair)),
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
                            .child(SharedString::from(reason)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(closed)),
                    );
                closed_section = closed_section.child(row);
            }
        }

        let body = v_flex()
            .id("trading-scroll")
            .size_full()
            .p_4()
            .gap_6()
            .overflow_y_scroll()
            .child(stats_row)
            .child(open_section)
            .child(closed_section);

        v_flex().size_full().child(header).child(body)
    }

    // ---------- Backtest ----------

    pub(crate) fn render_backtest_view(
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
                    .child(if self.backtest_loading {
                        "Backtest · loading…"
                    } else {
                        "Backtest"
                    }),
            )
            .child(div().flex_1())
            .child(
                Button::new("bt-refresh")
                    .label("Refresh")
                    .small()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.refresh_backtest(id_refresh.clone(), cx)
                    })),
            );

        // Pull interesting bits out of show_config to summarise the live
        // bot's strategy configuration, which is the closest thing to
        // "backtest settings" available from the running process.
        let strategy = self
            .bot_show_config
            .as_ref()
            .and_then(|v| v.get("strategy"))
            .and_then(|v| v.as_str())
            .unwrap_or("—")
            .to_string();
        let timeframe = self
            .bot_show_config
            .as_ref()
            .and_then(|v| v.get("timeframe"))
            .and_then(|v| v.as_str())
            .unwrap_or("—")
            .to_string();
        let stake_currency = self
            .bot_show_config
            .as_ref()
            .and_then(|v| v.get("stake_currency"))
            .and_then(|v| v.as_str())
            .unwrap_or("—")
            .to_string();
        let max_open = self
            .bot_show_config
            .as_ref()
            .and_then(|v| v.get("max_open_trades"))
            .map(|v| v.to_string())
            .unwrap_or_else(|| "—".into());
        let exchange = self
            .bot_show_config
            .as_ref()
            .and_then(|v| v.get("exchange"))
            .and_then(|v| v.as_str())
            .unwrap_or("—")
            .to_string();

        let summary = h_flex()
            .gap_3()
            .flex_wrap()
            .child(stat_card(
                theme,
                "Strategy",
                SharedString::from(strategy),
                None,
            ))
            .child(stat_card(
                theme,
                "Timeframe",
                SharedString::from(timeframe),
                None,
            ))
            .child(stat_card(
                theme,
                "Stake",
                SharedString::from(stake_currency),
                None,
            ))
            .child(stat_card(
                theme,
                "Max Open",
                SharedString::from(max_open),
                None,
            ))
            .child(stat_card(
                theme,
                "Exchange",
                SharedString::from(exchange),
                None,
            ));

        // ---- Per-pair performance ----
        let perf_arr = self
            .bot_performance
            .as_ref()
            .and_then(|v| v.as_array())
            .map(|a| a.as_slice())
            .unwrap_or(&[]);

        let th = |label: &'static str, w: f32| {
            div()
                .w(px(w))
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(label)
        };

        let mut perf_section = v_flex().gap_2().child(
            div()
                .text_sm()
                .text_color(theme.foreground)
                .child(SharedString::from(format!(
                    "Per-Pair Performance ({})",
                    perf_arr.len()
                ))),
        );
        if perf_arr.is_empty() {
            perf_section = perf_section.child(
                div()
                    .py_3()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(if self.backtest_loading {
                        "Loading…"
                    } else {
                        "No performance data yet."
                    }),
            );
        } else {
            perf_section = perf_section.child(
                h_flex()
                    .w_full()
                    .px_2()
                    .py_1()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(th("Pair", 160.))
                    .child(th("Count", 80.))
                    .child(th("Profit", 140.))
                    .child(
                        div()
                            .flex_1()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child("%"),
                    ),
            );
            for p in perf_arr {
                let pair = p
                    .get("pair")
                    .and_then(|v| v.as_str())
                    .unwrap_or("?")
                    .to_string();
                let count = p.get("count").and_then(|v| v.as_i64()).unwrap_or(0);
                let profit_abs = p.get("profit_abs").and_then(|v| v.as_f64());
                let profit_pct = p.get("profit_pct").and_then(|v| v.as_f64());

                let profit_color = match profit_abs {
                    Some(v) if v > 0.0 => gpui::rgb(0x22C55E).into(),
                    Some(v) if v < 0.0 => gpui::rgb(0xEF4444).into(),
                    _ => theme.foreground,
                };

                let row = h_flex()
                    .w_full()
                    .px_2()
                    .py_1()
                    .text_sm()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .w(px(160.))
                            .text_color(theme.foreground)
                            .child(SharedString::from(pair)),
                    )
                    .child(
                        div()
                            .w(px(80.))
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(count.to_string())),
                    )
                    .child(
                        div()
                            .w(px(140.))
                            .text_color(profit_color)
                            .child(SharedString::from(
                                profit_abs
                                    .map(|v| format!("{v:+.4}"))
                                    .unwrap_or_else(|| "-".into()),
                            )),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_color(profit_color)
                            .child(SharedString::from(
                                profit_pct
                                    .map(|v| format!("{v:+.2}%"))
                                    .unwrap_or_else(|| "-".into()),
                            )),
                    );
                perf_section = perf_section.child(row);
            }
        }

        let note = div()
            .p_3()
            .rounded_md()
            .bg(theme.secondary)
            .text_sm()
            .text_color(theme.muted_foreground)
            .child(
                "Full backtesting (running `freqtrade backtesting --config ...`) is a CLI \
                 workflow. The fields above summarise the currently-configured strategy \
                 and realised per-pair performance of the live bot.",
            );

        let body = v_flex()
            .id("bt-scroll")
            .size_full()
            .p_4()
            .gap_6()
            .overflow_y_scroll()
            .child(summary)
            .child(note)
            .child(perf_section);

        v_flex().size_full().child(header).child(body)
    }

    // ---------- Charts ----------

    pub(crate) fn render_charts_view(
        &self,
        agent_id: String,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let id_refresh = agent_id.clone();

        let tf_btn = |tf: &'static str, id: &'static str| {
            let mut b = Button::new(id).label(tf).small();
            if self.chart_timeframe == tf {
                b = b.primary();
            }
            b.on_click(cx.listener(move |this, _, _, cx| this.set_chart_timeframe(tf, cx)))
        };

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
                    .child(if self.chart_loading {
                        "Charts · loading…"
                    } else {
                        "Charts"
                    }),
            )
            .child(div().flex_1())
            .child(div().w(px(220.)).child(Input::new(&self.chart_pair)))
            .child(tf_btn("1m", "tf-1m"))
            .child(tf_btn("5m", "tf-5m"))
            .child(tf_btn("15m", "tf-15m"))
            .child(tf_btn("1h", "tf-1h"))
            .child(tf_btn("4h", "tf-4h"))
            .child(tf_btn("1d", "tf-1d"))
            .child(
                Button::new("charts-refresh")
                    .label("Refresh")
                    .small()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.refresh_chart(id_refresh.clone(), cx)
                    })),
            );

        // Whitelist (clickable pills, clicking one fills the pair input).
        let wl: Vec<String> = self
            .bot_whitelist
            .as_ref()
            .and_then(|v| v.get("whitelist"))
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();

        let mut whitelist_row = h_flex().w_full().gap_2().flex_wrap().child(
            div()
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(format!(
                    "Whitelist ({}):",
                    wl.len()
                ))),
        );
        for pair in &wl {
            let pair_str = pair.clone();
            whitelist_row = whitelist_row.child(
                div()
                    .id(SharedString::from(format!("wl-{pair_str}")))
                    .px_2()
                    .py_1()
                    .rounded_sm()
                    .border_1()
                    .border_color(theme.border)
                    .bg(theme.secondary)
                    .text_xs()
                    .text_color(theme.foreground)
                    .cursor_pointer()
                    .child(SharedString::from(pair.clone()))
                    .on_click(cx.listener({
                        let id_for_btn = agent_id.clone();
                        move |this, _, window, cx| {
                            let p = pair_str.clone();
                            this.chart_pair
                                .update(cx, |s, cx| s.set_value(p, window, cx));
                            this.refresh_chart(id_for_btn.clone(), cx);
                        }
                    })),
            );
        }

        // Candle body: list last N candles.
        // `pair_candles` returns {data: [[timestamp, open, high, low, close, volume, ...], ...], ...}.
        let candle_rows: &[serde_json::Value] = self
            .bot_candles
            .as_ref()
            .and_then(|v| v.get("data"))
            .and_then(|v| v.as_array())
            .map(|a| a.as_slice())
            .unwrap_or(&[]);

        let th = |label: &'static str, w: f32| {
            div()
                .w(px(w))
                .text_xs()
                .text_color(theme.muted_foreground)
                .child(label)
        };

        let mut candles_section = v_flex().gap_2().child(
            div()
                .text_sm()
                .text_color(theme.foreground)
                .child(SharedString::from(format!(
                    "Candles ({})",
                    candle_rows.len()
                ))),
        );
        if candle_rows.is_empty() {
            candles_section = candles_section.child(
                div()
                    .py_3()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(if self.chart_loading {
                        "Loading candles…"
                    } else {
                        "No data. Select a pair and timeframe, then click Refresh."
                    }),
            );
        } else {
            candles_section = candles_section.child(
                h_flex()
                    .w_full()
                    .px_2()
                    .py_1()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(th("Time", 180.))
                    .child(th("Open", 110.))
                    .child(th("High", 110.))
                    .child(th("Low", 110.))
                    .child(th("Close", 110.))
                    .child(
                        div()
                            .flex_1()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child("Volume"),
                    ),
            );

            // Show the most recent 50 rows (the last in the array).
            let start = candle_rows.len().saturating_sub(50);
            for row in &candle_rows[start..] {
                let arr = row.as_array().map(Vec::as_slice).unwrap_or(&[]);
                let col = |i: usize| arr.get(i);
                let time = col(0)
                    .and_then(|v| v.as_str().map(str::to_string))
                    .or_else(|| col(0).and_then(|v| v.as_i64()).map(|v| v.to_string()))
                    .unwrap_or_default()
                    .replace('T', " ")
                    .split('.')
                    .next()
                    .unwrap_or("")
                    .to_string();
                let open = col(1).and_then(|v| v.as_f64());
                let high = col(2).and_then(|v| v.as_f64());
                let low = col(3).and_then(|v| v.as_f64());
                let close = col(4).and_then(|v| v.as_f64());
                let volume = col(5).and_then(|v| v.as_f64());

                let close_color = match (open, close) {
                    (Some(o), Some(c)) if c > o => gpui::rgb(0x22C55E).into(),
                    (Some(o), Some(c)) if c < o => gpui::rgb(0xEF4444).into(),
                    _ => theme.foreground,
                };

                let num = |v: Option<f64>| {
                    SharedString::from(
                        v.map(|x| format!("{x:.6}"))
                            .unwrap_or_else(|| "-".into()),
                    )
                };

                let r = h_flex()
                    .w_full()
                    .px_2()
                    .py_1()
                    .text_sm()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .w(px(180.))
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(time)),
                    )
                    .child(
                        div()
                            .w(px(110.))
                            .text_color(theme.foreground)
                            .child(num(open)),
                    )
                    .child(
                        div()
                            .w(px(110.))
                            .text_color(theme.foreground)
                            .child(num(high)),
                    )
                    .child(
                        div()
                            .w(px(110.))
                            .text_color(theme.foreground)
                            .child(num(low)),
                    )
                    .child(
                        div()
                            .w(px(110.))
                            .text_color(close_color)
                            .child(num(close)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .text_color(theme.muted_foreground)
                            .child(num(volume)),
                    );
                candles_section = candles_section.child(r);
            }
        }

        let body = v_flex()
            .id("charts-scroll")
            .size_full()
            .p_4()
            .gap_6()
            .overflow_y_scroll()
            .child(whitelist_row)
            .child(candles_section);

        v_flex().size_full().child(header).child(body)
    }

    // ---------- Settings ----------

    pub(crate) fn render_settings_view(
        &self,
        agent_id: String,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let id_save = agent_id.clone();
        let id_reload = agent_id.clone();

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
                    .child(if self.settings_saving {
                        "Settings · saving…"
                    } else {
                        "Settings"
                    }),
            )
            .child(div().flex_1())
            .child(
                Button::new("set-reload")
                    .label("Reload Bot Config")
                    .small()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.reload_agent_config(id_reload.clone(), cx)
                    })),
            )
            .child(
                Button::new("set-save")
                    .label("Save")
                    .small()
                    .primary()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.save_settings(id_save.clone(), cx)
                    })),
            );

        // A uniform editable row: label on the left, input on the right.
        let field = |label: &'static str, input: gpui::AnyElement| {
            v_flex()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(label),
                )
                .child(input)
        };

        // Same row but rendered as "read-only" plain text (symbol / directory
        // / architecture are not mutable via `UpdateAgentRequest`).
        let ro_field = |label: &'static str, value: SharedString| {
            v_flex()
                .gap_1()
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(label),
                )
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.secondary)
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(value),
                )
        };

        let agent = self.agents.iter().find(|a| a.id == agent_id);
        let symbol_val: SharedString = agent
            .map(|a| a.symbol.clone())
            .unwrap_or_default()
            .into();
        let directory_val: SharedString = agent
            .map(|a| a.directory.clone())
            .unwrap_or_default()
            .into();
        let architecture_val: SharedString = agent
            .map(|a| a.architecture.clone())
            .unwrap_or_default()
            .into();

        let form = v_flex()
            .w_full()
            .max_w(px(720.))
            .gap_3()
            .child(field("Name", Input::new(&self.set_name).into_any_element()))
            .child(field(
                "Description",
                Input::new(&self.set_description).into_any_element(),
            ))
            .child(ro_field("Symbol (read-only)", symbol_val))
            .child(ro_field("Directory (read-only)", directory_val))
            .child(ro_field("Architecture (read-only)", architecture_val))
            .child(field(
                "Parameters (CLI args)",
                Input::new(&self.set_parameters).into_any_element(),
            ))
            .child(field(
                "Environment Variables",
                Input::new(&self.set_env_vars).into_any_element(),
            ))
            .child(field(
                "Instance Config JSON (freqtrade REST)",
                Input::new(&self.set_config_json).into_any_element(),
            ));

        let help = div()
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(
                "Symbol, directory and architecture are immutable after the \
                 agent is created; delete and re-create the agent to change \
                 them. Instance Config JSON is parsed server-side to locate \
                 the freqtrade REST API for live dashboards.",
            );

        let body = v_flex()
            .id("settings-scroll")
            .size_full()
            .p_4()
            .gap_4()
            .overflow_y_scroll()
            .child(form)
            .child(help);

        v_flex().size_full().child(header).child(body)
    }
}
