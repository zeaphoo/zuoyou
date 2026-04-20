//! Rendering for the Login / Main screens (Dashboard, Agents, Trades) plus
//! the shared TitleBar and status bar. Pure view functions on `Console` —
//! they don't mutate state; they only produce the element tree.

use gpui::{
    div, prelude::FluentBuilder as _, px, Context, IntoElement, ParentElement, SharedString,
    Styled, Window,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    h_flex,
    input::Input,
    v_flex, ActiveTheme, Sizable, TitleBar,
};

use crate::app::{Console, Screen, Tab};
use crate::models::TradingAgent;

impl Console {
    pub(crate) fn render_login_body(
        &self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .bg(theme.background)
            .gap_4()
            .child(
                div()
                    .text_2xl()
                    .text_color(theme.foreground)
                    .child("Zuoyou Console"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(format!(
                        "Backend: {}",
                        self.api.base_url()
                    ))),
            )
            .child(
                v_flex()
                    .w(px(320.))
                    .gap_2()
                    .child(Input::new(&self.username))
                    .child(Input::new(&self.password))
                    .child(
                        Button::new("login-btn")
                            .primary()
                            .label(if self.logging_in { "Signing in…" } else { "Sign in" })
                            .on_click(cx.listener(|this, _, _, cx| this.do_login(cx))),
                    )
                    .when_some(self.login_error.clone(), |el, err| {
                        el.child(
                            div()
                                .text_sm()
                                .text_color(gpui::rgb(0xE5484D))
                                .child(err),
                        )
                    }),
            )
    }

    pub(crate) fn render_tab_bar(
        &self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let current = match self.screen {
            Screen::Main { tab } => tab,
            _ => Tab::Dashboard,
        };
        let tab_btn = |label: &'static str, t: Tab, id: &'static str| {
            let selected = current == t;
            let mut b = Button::new(id).label(label).small();
            if selected {
                b = b.primary();
            }
            b.on_click(cx.listener(move |this, _, _, cx| this.switch_tab(t, cx)))
        };

        // Content we place inside the system TitleBar: title, tabs, and the
        // refresh / logout buttons. The TitleBar widget itself renders the
        // traffic-light / min-max-close window controls.
        TitleBar::new().child(
            h_flex()
                .w_full()
                .px_4()
                .gap_2()
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.foreground)
                        .child("Zuoyou Console"),
                )
                .child(div().flex_1())
                .child(tab_btn("Dashboard", Tab::Dashboard, "tab-dashboard"))
                .child(tab_btn("Agents", Tab::Agents, "tab-agents"))
                .child(tab_btn("Trades", Tab::Trades, "tab-trades"))
                .child(
                    Button::new("new-agent")
                        .label("+ New Agent")
                        .small()
                        .primary()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_create_dialog(window, cx)
                        })),
                )
                .child(
                    Button::new("refresh")
                        .label("Refresh")
                        .small()
                        .on_click(cx.listener(|this, _, _, cx| this.refresh_all(cx))),
                )
                .child(
                    Button::new("logout")
                        .label("Logout")
                        .small()
                        .on_click(cx.listener(|this, _, _, cx| this.logout(cx))),
                ),
        )
    }

    pub(crate) fn render_status_bar(
        &self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        h_flex()
            .w_full()
            .px_4()
            .py_1()
            .gap_2()
            .border_t_1()
            .border_color(theme.border)
            .bg(theme.sidebar)
            .text_xs()
            .text_color(theme.muted_foreground)
            .child(SharedString::from(format!("API: {}", self.api.base_url())))
            .child(div().flex_1())
            .when_some(self.user.clone(), |el, u| {
                el.child(SharedString::from(format!("{} ({})", u.username, u.role)))
            })
            .when_some(self.status.clone(), |el, s| {
                el.child(div().child("·")).child(s)
            })
    }

    pub(crate) fn render_dashboard(
        &self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let mut root = v_flex().p_6().gap_4().size_full();

        if let Some(d) = &self.dashboard {
            let card = |title: &'static str, value: SharedString| {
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
                    .child(div().text_xl().text_color(theme.foreground).child(value))
            };

            root = root.child(
                h_flex()
                    .gap_3()
                    .flex_wrap()
                    .child(card(
                        "Total Agents",
                        format!("{}", d.agents.total_agents).into(),
                    ))
                    .child(card(
                        "Running",
                        format!("{}", d.agents.running_agents).into(),
                    ))
                    .child(card(
                        "Stopped",
                        format!("{}", d.agents.stopped_agents).into(),
                    ))
                    .child(card(
                        "Errored",
                        format!("{}", d.agents.error_agents).into(),
                    ))
                    .child(card(
                        "Total Trades",
                        format!("{}", d.trading.total_trades).into(),
                    ))
                    .child(card(
                        "Total PnL",
                        format!("{:.4}", d.trading.total_pnl).into(),
                    ))
                    .child(card(
                        "Win rate",
                        format!("{:.2}%", d.trading.win_rate * 100.0).into(),
                    )),
            );

            root = root.child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(format!(
                        "{} recent trades · {} agents tracked",
                        d.recent_trades.len(),
                        d.agent_states.len()
                    ))),
            );
        } else {
            root = root.child(
                div()
                    .text_color(theme.muted_foreground)
                    .child("Loading dashboard…"),
            );
        }

        root
    }

    pub(crate) fn render_agents(
        &self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let mut root = v_flex().p_6().gap_4().size_full();
        root = root.child(
            div()
                .text_lg()
                .text_color(theme.foreground)
                .child(SharedString::from(format!(
                    "Trading Agents ({})",
                    self.agents.len()
                ))),
        );

        if self.agents.is_empty() {
            root = root.child(
                div()
                    .text_color(theme.muted_foreground)
                    .child("No agents yet. Click \"+ New Agent\" in the title bar to create one."),
            );
            return root;
        }

        // Card grid: cards are fixed width, wrap horizontally.
        let mut grid = h_flex().w_full().flex_wrap().gap_4();
        for a in &self.agents {
            grid = grid.child(self.render_agent_card(a, cx));
        }
        root = root.child(grid);
        root
    }

    fn render_agent_card(
        &self,
        a: &TradingAgent,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let id_view = a.id.clone();
        let id_start = a.id.clone();
        let id_stop = a.id.clone();
        let id_del = a.id.clone();
        let name_del = a.name.clone();

        let (badge_bg, badge_fg) = match a.status.as_str() {
            "running" => (gpui::rgb(0x22C55E).into(), gpui::rgb(0xFFFFFF).into()),
            "error" => (gpui::rgb(0xE5484D).into(), gpui::rgb(0xFFFFFF).into()),
            _ => (theme.secondary, theme.secondary_foreground),
        };

        let mut card = v_flex()
            .w(px(360.))
            .p_4()
            .gap_3()
            .rounded_md()
            .border_1()
            .border_color(theme.border)
            .bg(theme.secondary);

        // Header row: name + status badge
        card = card.child(
            h_flex()
                .w_full()
                .justify_between()
                .items_start()
                .child(
                    div()
                        .text_color(theme.foreground)
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(SharedString::from(a.name.clone())),
                )
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .text_xs()
                        .bg(badge_bg)
                        .text_color(badge_fg)
                        .child(SharedString::from(a.status.clone())),
                ),
        );

        // Metadata rows
        let meta = |label: &'static str, value: SharedString| {
            h_flex()
                .gap_2()
                .text_sm()
                .child(
                    div()
                        .w(px(96.))
                        .text_color(theme.muted_foreground)
                        .child(label),
                )
                .child(div().flex_1().text_color(theme.foreground).child(value))
        };
        card = card
            .child(meta("Symbol", SharedString::from(a.symbol.clone())))
            .child(meta(
                "Architecture",
                SharedString::from(a.architecture.clone()),
            ))
            .child(meta("Directory", SharedString::from(a.directory.clone())))
            .child(meta(
                "Created",
                SharedString::from(a.created_at.split('T').next().unwrap_or("").to_string()),
            ));

        if let Some(desc) = a.description.as_ref().filter(|s| !s.trim().is_empty()) {
            card = card.child(
                div()
                    .text_sm()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(desc.clone())),
            );
        }

        if let Some(err) = a.last_error.as_ref().filter(|s| !s.trim().is_empty()) {
            card = card.child(
                div()
                    .text_sm()
                    .text_color(gpui::rgb(0xE5484D))
                    .child(SharedString::from(err.clone())),
            );
        }

        // Action row: View / Start / Stop / Delete
        card = card.child(
            h_flex()
                .w_full()
                .gap_2()
                .pt_2()
                .child(
                    Button::new(SharedString::from(format!("view-{}", a.id)))
                        .label("View")
                        .small()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_bot_detail(id_view.clone(), cx)
                        })),
                )
                .child(
                    Button::new(SharedString::from(format!("start-{}", a.id)))
                        .label("Start")
                        .small()
                        .primary()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.start_agent(id_start.clone(), cx)
                        })),
                )
                .child(
                    Button::new(SharedString::from(format!("stop-{}", a.id)))
                        .label("Stop")
                        .small()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.stop_agent(id_stop.clone(), cx)
                        })),
                )
                .child(div().flex_1())
                .child(
                    Button::new(SharedString::from(format!("del-{}", a.id)))
                        .label("Delete")
                        .small()
                        .danger()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_delete_confirm(
                                id_del.clone(),
                                name_del.clone(),
                                window,
                                cx,
                            )
                        })),
                ),
        );

        card
    }

    pub(crate) fn render_trades(
        &self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme();
        let mut list = v_flex().p_6().gap_2().size_full();
        list = list.child(
            div()
                .text_lg()
                .text_color(theme.foreground)
                .child(SharedString::from(format!(
                    "Trades ({})",
                    self.trades.len()
                ))),
        );

        let header = h_flex()
            .w_full()
            .py_2()
            .px_3()
            .gap_2()
            .text_xs()
            .text_color(theme.muted_foreground)
            .border_b_1()
            .border_color(theme.border)
            .child(div().w(px(220.)).child("Executed At"))
            .child(div().w(px(120.)).child("Symbol"))
            .child(div().w(px(80.)).child("Side"))
            .child(div().w(px(120.)).child("Price"))
            .child(div().w(px(120.)).child("Quantity"))
            .child(div().w(px(120.)).child("PnL"))
            .child(div().flex_1().child("Agent"));
        list = list.child(header);

        for t in &self.trades {
            let side_color = if t.side.eq_ignore_ascii_case("buy") {
                gpui::rgb(0x22C55E)
            } else {
                gpui::rgb(0xE5484D)
            };
            let row = h_flex()
                .w_full()
                .py_2()
                .px_3()
                .gap_2()
                .border_b_1()
                .border_color(theme.border)
                .child(
                    div()
                        .w(px(220.))
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(t.executed_at.clone())),
                )
                .child(
                    div()
                        .w(px(120.))
                        .text_color(theme.foreground)
                        .child(SharedString::from(t.symbol.clone())),
                )
                .child(
                    div()
                        .w(px(80.))
                        .text_color(side_color)
                        .child(SharedString::from(t.side.clone())),
                )
                .child(
                    div()
                        .w(px(120.))
                        .text_color(theme.foreground)
                        .child(SharedString::from(format!("{:.6}", t.price))),
                )
                .child(
                    div()
                        .w(px(120.))
                        .text_color(theme.foreground)
                        .child(SharedString::from(format!("{:.6}", t.quantity))),
                )
                .child(
                    div()
                        .w(px(120.))
                        .text_color(theme.foreground)
                        .child(SharedString::from(match t.pnl {
                            Some(v) => format!("{v:+.4}"),
                            None => "-".to_string(),
                        })),
                )
                .child(
                    div()
                        .flex_1()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(t.agent_id.clone())),
                );
            list = list.child(row);
        }

        list
    }
}
