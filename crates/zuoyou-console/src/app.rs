//! Root view of the zuoyou-console desktop app.
//!
//! Implements a minimal Flux-style state machine:
//!
//!   `Screen::Login`  ──login ok──▶  `Screen::Main { tab }`
//!
//! and dispatches async HTTP calls to `ApiClient` via `cx.spawn`.

use gpui::{
    div, prelude::FluentBuilder as _, px, AppContext, Context, Entity, IntoElement,
    ParentElement, Render, SharedString, Styled, Window,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    h_flex,
    input::{Input, InputState},
    v_flex, ActiveTheme, Sizable, TitleBar,
};

use crate::api::ApiClient;
use crate::models::{DashboardData, TradeRecord, TradingAgent, UserInfo};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    Agents,
    Trades,
}

pub enum Screen {
    Login,
    Main { tab: Tab },
}

pub struct Console {
    pub api: ApiClient,
    pub screen: Screen,

    // Login state
    pub username: Entity<InputState>,
    pub password: Entity<InputState>,
    pub login_error: Option<SharedString>,
    pub logging_in: bool,

    // Logged-in user
    pub user: Option<UserInfo>,

    // Data caches
    pub dashboard: Option<DashboardData>,
    pub agents: Vec<TradingAgent>,
    pub trades: Vec<TradeRecord>,

    pub status: Option<SharedString>,
}

impl Console {
    pub fn new(api: ApiClient, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let username = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Username")
        });
        let password = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Password").masked(true)
        });

        Self {
            api,
            screen: Screen::Login,
            username,
            password,
            login_error: None,
            logging_in: false,
            user: None,
            dashboard: None,
            agents: vec![],
            trades: vec![],
            status: None,
        }
    }

    // ------- actions -------

    fn do_login(&mut self, cx: &mut Context<Self>) {
        if self.logging_in {
            return;
        }
        let user = self.username.read(cx).value().to_string();
        let pass = self.password.read(cx).value().to_string();
        self.login_error = None;
        self.logging_in = true;
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let res = api.login(&user, &pass).await;
            let _ = this.update(cx, |this, cx| {
                this.logging_in = false;
                match res {
                    Ok(resp) => {
                        this.user = Some(resp.user);
                        this.screen = Screen::Main { tab: Tab::Dashboard };
                        this.refresh_all(cx);
                    }
                    Err(e) => {
                        this.login_error = Some(SharedString::from(format!("{e}")));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn logout(&mut self, cx: &mut Context<Self>) {
        self.api.set_token(None);
        self.user = None;
        self.dashboard = None;
        self.agents.clear();
        self.trades.clear();
        self.screen = Screen::Login;
        cx.notify();
    }

    fn switch_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.screen = Screen::Main { tab };
        match tab {
            Tab::Dashboard => self.refresh_dashboard(cx),
            Tab::Agents => self.refresh_agents(cx),
            Tab::Trades => self.refresh_trades(cx),
        }
        cx.notify();
    }

    fn refresh_all(&mut self, cx: &mut Context<Self>) {
        self.refresh_dashboard(cx);
        self.refresh_agents(cx);
        self.refresh_trades(cx);
    }

    fn refresh_dashboard(&mut self, cx: &mut Context<Self>) {
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let r = api.dashboard().await;
            let _ = this.update(cx, |this, cx| {
                match r {
                    Ok(d) => this.dashboard = Some(d),
                    Err(e) => this.status = Some(format!("dashboard: {e}").into()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn refresh_agents(&mut self, cx: &mut Context<Self>) {
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let r = api.agents().await;
            let _ = this.update(cx, |this, cx| {
                match r {
                    Ok(a) => this.agents = a,
                    Err(e) => this.status = Some(format!("agents: {e}").into()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn refresh_trades(&mut self, cx: &mut Context<Self>) {
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let r = api.trades().await;
            let _ = this.update(cx, |this, cx| {
                match r {
                    Ok(t) => this.trades = t,
                    Err(e) => this.status = Some(format!("trades: {e}").into()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn start_agent(&mut self, id: String, cx: &mut Context<Self>) {
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let r = api.start_agent(&id).await;
            let _ = this.update(cx, |this, cx| {
                match r {
                    Ok(_) => this.status = Some(format!("started {id}").into()),
                    Err(e) => this.status = Some(format!("start failed: {e}").into()),
                }
                this.refresh_agents(cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn stop_agent(&mut self, id: String, cx: &mut Context<Self>) {
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let r = api.stop_agent(&id).await;
            let _ = this.update(cx, |this, cx| {
                match r {
                    Ok(_) => this.status = Some(format!("stopped {id}").into()),
                    Err(e) => this.status = Some(format!("stop failed: {e}").into()),
                }
                this.refresh_agents(cx);
                cx.notify();
            });
        })
        .detach();
    }

    // ------- rendering -------

    fn render_login_body(&self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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

    fn render_tab_bar(&self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
        TitleBar::new()
            .child(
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

    fn render_dashboard(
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

    fn render_agents(&self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let mut list = v_flex().p_6().gap_2().size_full();
        list = list.child(
            div()
                .text_lg()
                .text_color(theme.foreground)
                .child(SharedString::from(format!(
                    "Agents ({})",
                    self.agents.len()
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
            .child(div().w(px(160.)).child("Name"))
            .child(div().w(px(120.)).child("Symbol"))
            .child(div().w(px(100.)).child("Status"))
            .child(div().w(px(140.)).child("Architecture"))
            .child(div().flex_1().child("Directory"))
            .child(div().w(px(180.)).child("Actions"));
        list = list.child(header);

        for a in &self.agents {
            let id_start = a.id.clone();
            let id_stop = a.id.clone();
            let status_color = match a.status.as_str() {
                "running" => gpui::rgb(0x22C55E).into(),
                "error" => gpui::rgb(0xE5484D).into(),
                _ => theme.muted_foreground,
            };
            let row = h_flex()
                .w_full()
                .py_2()
                .px_3()
                .gap_2()
                .items_center()
                .border_b_1()
                .border_color(theme.border)
                .child(
                    div()
                        .w(px(160.))
                        .text_color(theme.foreground)
                        .child(SharedString::from(a.name.clone())),
                )
                .child(
                    div()
                        .w(px(120.))
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(a.symbol.clone())),
                )
                .child(
                    div()
                        .w(px(100.))
                        .text_color(status_color)
                        .child(SharedString::from(a.status.clone())),
                )
                .child(
                    div()
                        .w(px(140.))
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(a.architecture.clone())),
                )
                .child(
                    div()
                        .flex_1()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(a.directory.clone())),
                )
                .child(
                    h_flex()
                        .w(px(180.))
                        .gap_2()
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
                                .danger()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.stop_agent(id_stop.clone(), cx)
                                })),
                        ),
                );
            list = list.child(row);
        }

        list
    }

    fn render_trades(&self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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

    fn render_status_bar(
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
        };

        div().size_full().child(body)
    }
}
