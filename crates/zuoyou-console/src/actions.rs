//! Action methods on `Console` — everything that mutates state or spawns
//! async work (HTTP calls, dialogs, navigation). Pure rendering lives in
//! `views_main.rs` and `views_bot.rs`.

use gpui::{div, Context, IntoElement, ParentElement, SharedString, Styled, Window};
use gpui_component::{
    dialog::Dialog,
    input::Input,
    v_flex, WindowExt,
};

use crate::app::{parse_log_entries, Console, Screen, SubTab, Tab};
use crate::models::{CreateAgentRequest, UpdateAgentRequest};
use crate::session;

impl Console {
    // ---- auth ----

    pub(crate) fn do_login(&mut self, cx: &mut Context<Self>) {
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
                        // Persist so the next launch skips the login screen.
                        let _ = session::save(&session::Session {
                            backend: this.api.base_url().to_string(),
                            token: resp.token.clone(),
                        });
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

    pub(crate) fn logout(&mut self, cx: &mut Context<Self>) {
        self.api.set_token(None);
        session::clear();
        self.user = None;
        self.dashboard = None;
        self.agents.clear();
        self.trades.clear();
        self.screen = Screen::Login;
        cx.notify();
    }

    // ---- main-screen data ----

    pub(crate) fn switch_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.screen = Screen::Main { tab };
        match tab {
            Tab::Dashboard => self.refresh_dashboard(cx),
            Tab::Agents => self.refresh_agents(cx),
            Tab::Trades => self.refresh_trades(cx),
        }
        cx.notify();
    }

    pub(crate) fn refresh_all(&mut self, cx: &mut Context<Self>) {
        self.refresh_dashboard(cx);
        self.refresh_agents(cx);
        self.refresh_trades(cx);
    }

    pub(crate) fn refresh_dashboard(&mut self, cx: &mut Context<Self>) {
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

    pub(crate) fn refresh_agents(&mut self, cx: &mut Context<Self>) {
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

    pub(crate) fn refresh_trades(&mut self, cx: &mut Context<Self>) {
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

    // ---- agent CRUD + lifecycle ----

    pub(crate) fn start_agent(&mut self, id: String, cx: &mut Context<Self>) {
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

    pub(crate) fn stop_agent(&mut self, id: String, cx: &mut Context<Self>) {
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

    pub(crate) fn do_create_agent(
        &mut self,
        req: CreateAgentRequest,
        cx: &mut Context<Self>,
    ) {
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let r = api.create_agent(req).await;
            let _ = this.update(cx, |this, cx| {
                match r {
                    Ok(a) => this.status = Some(format!("created {}", a.name).into()),
                    Err(e) => this.status = Some(format!("create failed: {e}").into()),
                }
                this.refresh_agents(cx);
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn do_delete_agent(&mut self, id: String, cx: &mut Context<Self>) {
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let r = api.delete_agent(&id).await;
            let _ = this.update(cx, |this, cx| {
                match r {
                    Ok(()) => this.status = Some(format!("deleted {id}").into()),
                    Err(e) => this.status = Some(format!("delete failed: {e}").into()),
                }
                this.refresh_agents(cx);
                cx.notify();
            });
        })
        .detach();
    }

    #[allow(dead_code)]
    pub(crate) fn do_update_agent(
        &mut self,
        id: String,
        req: UpdateAgentRequest,
        cx: &mut Context<Self>,
    ) {
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let r = api.update_agent(&id, req).await;
            let _ = this.update(cx, |this, cx| {
                match r {
                    Ok(_) => this.status = Some(format!("updated {id}").into()),
                    Err(e) => this.status = Some(format!("update failed: {e}").into()),
                }
                this.refresh_agents(cx);
                cx.notify();
            });
        })
        .detach();
    }

    // ---- dialogs ----

    pub(crate) fn open_create_dialog(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = self.new_name.clone();
        let sym = self.new_symbol.clone();
        let dir = self.new_directory.clone();
        let desc = self.new_description.clone();
        let this = cx.weak_entity();

        window.open_dialog(cx, move |dialog: Dialog, _window, _cx| {
            let name = name.clone();
            let sym = sym.clone();
            let dir = dir.clone();
            let desc = desc.clone();
            let this = this.clone();

            let field = |label: &'static str, input: gpui::AnyElement| {
                v_flex()
                    .gap_1()
                    .child(div().text_xs().child(label))
                    .child(input)
            };

            dialog
                .title("Create New Agent")
                .child(
                    v_flex()
                        .gap_3()
                        .p_2()
                        .child(field("Name", Input::new(&name).into_any_element()))
                        .child(field("Symbol", Input::new(&sym).into_any_element()))
                        .child(field("Directory", Input::new(&dir).into_any_element()))
                        .child(field(
                            "Description",
                            Input::new(&desc).into_any_element(),
                        )),
                )
                .confirm()
                .on_ok(move |_, _, cx| {
                    let n = name.read(cx).value().to_string();
                    let s = sym.read(cx).value().to_string();
                    let d = dir.read(cx).value().to_string();
                    let desc_val = desc.read(cx).value().to_string();

                    if n.trim().is_empty() || s.trim().is_empty() || d.trim().is_empty() {
                        // Required fields missing → keep dialog open.
                        return false;
                    }

                    let req = CreateAgentRequest {
                        name: n,
                        symbol: s,
                        directory: d,
                        description: if desc_val.trim().is_empty() {
                            None
                        } else {
                            Some(desc_val)
                        },
                        architecture: None,
                    };
                    let _ = this.update(cx, |this, cx| {
                        this.do_create_agent(req, cx);
                    });
                    true
                })
        });
    }

    pub(crate) fn open_delete_confirm(
        &mut self,
        id: String,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let this = cx.weak_entity();
        window.open_dialog(cx, move |dialog: Dialog, _window, _cx| {
            let id = id.clone();
            let name = name.clone();
            let this = this.clone();
            dialog
                .title(SharedString::from(format!("Delete agent \"{name}\"?")))
                .child(
                    div()
                        .p_3()
                        .child("This action cannot be undone."),
                )
                .confirm()
                .on_ok(move |_, _, cx| {
                    let _ = this.update(cx, |this, cx| {
                        this.do_delete_agent(id.clone(), cx);
                    });
                    true
                })
        });
    }

    // ---- bot-detail navigation ----

    pub(crate) fn open_bot_detail(&mut self, id: String, cx: &mut Context<Self>) {
        self.screen = Screen::BotDetail {
            id: id.clone(),
            sub: SubTab::Dashboard,
        };
        self.logs.clear();
        self.bot_open_trades = None;
        self.bot_balance = None;
        self.bot_profit = None;
        self.refresh_bot_dashboard(id, cx);
        cx.notify();
    }

    pub(crate) fn back_to_main(&mut self, cx: &mut Context<Self>) {
        self.screen = Screen::Main { tab: Tab::Agents };
        cx.notify();
    }

    pub(crate) fn switch_sub_tab(&mut self, new_sub: SubTab, cx: &mut Context<Self>) {
        if let Screen::BotDetail { id, sub } = &mut self.screen {
            *sub = new_sub;
            let id = id.clone();
            match new_sub {
                SubTab::Logs => self.refresh_logs(id, cx),
                SubTab::Dashboard => self.refresh_bot_dashboard(id, cx),
                _ => {}
            }
            cx.notify();
        }
    }

    pub(crate) fn refresh_bot_dashboard(&mut self, id: String, cx: &mut Context<Self>) {
        if self.bot_loading {
            return;
        }
        self.bot_loading = true;
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            // Fire the three requests concurrently.
            let (trades, balance, profit) = tokio::join!(
                api.fetch_open_trades(&id),
                api.fetch_balance(&id),
                api.fetch_profit(&id),
            );
            let _ = this.update(cx, |this, cx| {
                this.bot_loading = false;
                match trades {
                    Ok(v) => this.bot_open_trades = Some(v),
                    Err(e) => this.status = Some(format!("open_trades: {e}").into()),
                }
                match balance {
                    Ok(v) => this.bot_balance = Some(v),
                    Err(e) => this.status = Some(format!("balance: {e}").into()),
                }
                match profit {
                    Ok(v) => this.bot_profit = Some(v),
                    Err(e) => this.status = Some(format!("profit: {e}").into()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn set_log_filter(
        &mut self,
        level: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.log_filter = level;
        cx.notify();
    }

    pub(crate) fn refresh_logs(&mut self, id: String, cx: &mut Context<Self>) {
        if self.logs_loading {
            return;
        }
        self.logs_loading = true;
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let r = api.fetch_logs(&id, 1000).await;
            let _ = this.update(cx, |this, cx| {
                this.logs_loading = false;
                match r {
                    Ok(json) => this.logs = parse_log_entries(&json),
                    Err(e) => this.status = Some(format!("logs: {e}").into()),
                }
                cx.notify();
            });
        })
        .detach();
    }

}
