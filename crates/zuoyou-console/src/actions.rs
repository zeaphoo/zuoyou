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

    pub(crate) fn switch_sub_tab(
        &mut self,
        new_sub: SubTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Screen::BotDetail { id, sub } = &mut self.screen {
            *sub = new_sub;
            let id = id.clone();
            match new_sub {
                SubTab::Logs => self.refresh_logs(id, cx),
                SubTab::Dashboard => self.refresh_bot_dashboard(id, cx),
                SubTab::Trading => self.refresh_trading(id, cx),
                SubTab::Backtest => self.refresh_backtest(id, cx),
                SubTab::Charts => self.refresh_chart(id, cx),
                SubTab::Settings => self.load_settings_form(id, window, cx),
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

    // ---- Trading sub-view ----

    pub(crate) fn refresh_trading(&mut self, id: String, cx: &mut Context<Self>) {
        if self.trading_loading {
            return;
        }
        self.trading_loading = true;
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let (open, closed, profit, balance, show) = tokio::join!(
                api.fetch_open_trades(&id),
                api.fetch_closed_trades(&id, 200),
                api.fetch_profit(&id),
                api.fetch_balance(&id),
                api.fetch_show_config(&id),
            );
            let _ = this.update(cx, |this, cx| {
                this.trading_loading = false;
                if let Ok(v) = open {
                    this.bot_open_trades = Some(v);
                }
                if let Ok(v) = closed {
                    this.bot_closed_trades = Some(v);
                }
                if let Ok(v) = profit {
                    this.bot_profit = Some(v);
                }
                if let Ok(v) = balance {
                    this.bot_balance = Some(v);
                }
                if let Ok(v) = show {
                    this.bot_show_config = Some(v);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn force_exit_trade(
        &mut self,
        id: String,
        trade_id: String,
        cx: &mut Context<Self>,
    ) {
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let r = api.force_exit(&id, &trade_id).await;
            let _ = this.update(cx, |this, cx| {
                match r {
                    Ok(_) => this.status = Some(format!("force-exit sent: {trade_id}").into()),
                    Err(e) => this.status = Some(format!("force-exit failed: {e}").into()),
                }
                // Re-pull open trades so UI reflects the exit.
                this.refresh_trading(id.clone(), cx);
                cx.notify();
            });
        })
        .detach();
    }

    // ---- Backtest sub-view ----

    pub(crate) fn refresh_backtest(&mut self, id: String, cx: &mut Context<Self>) {
        if self.backtest_loading {
            return;
        }
        self.backtest_loading = true;
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let (show, perf) = tokio::join!(
                api.fetch_show_config(&id),
                api.fetch_performance(&id),
            );
            let _ = this.update(cx, |this, cx| {
                this.backtest_loading = false;
                if let Ok(v) = show {
                    this.bot_show_config = Some(v);
                }
                if let Ok(v) = perf {
                    this.bot_performance = Some(v);
                }
                cx.notify();
            });
        })
        .detach();
    }

    // ---- Charts sub-view ----

    pub(crate) fn set_chart_timeframe(&mut self, tf: &str, cx: &mut Context<Self>) {
        self.chart_timeframe = tf.to_string();
        if let Screen::BotDetail { id, .. } = &self.screen {
            let id = id.clone();
            self.refresh_chart(id, cx);
        }
    }

    pub(crate) fn refresh_chart(&mut self, id: String, cx: &mut Context<Self>) {
        if self.chart_loading {
            return;
        }
        // Use the input's current value; if empty fall back to the agent's
        // symbol (which was used as the default when creating the agent).
        let mut pair = self.chart_pair.read(cx).value().to_string();
        if pair.trim().is_empty() {
            if let Some(a) = self.agents.iter().find(|a| a.id == id) {
                pair = a.symbol.clone();
            }
        }
        let timeframe = self.chart_timeframe.clone();

        self.chart_loading = true;
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let (wl, candles) = tokio::join!(
                api.fetch_whitelist(&id),
                async {
                    if pair.trim().is_empty() {
                        Ok(serde_json::json!({}))
                    } else {
                        api.fetch_pair_candles(&id, &pair, &timeframe, 200).await
                    }
                },
            );
            let _ = this.update(cx, |this, cx| {
                this.chart_loading = false;
                if let Ok(v) = wl {
                    this.bot_whitelist = Some(v);
                }
                match candles {
                    Ok(v) => this.bot_candles = Some(v),
                    Err(e) => this.status = Some(format!("candles: {e}").into()),
                }
                cx.notify();
            });
        })
        .detach();
    }

    // ---- Settings sub-view ----

    /// Pre-fill the settings form inputs from the cached agent record (or
    /// via an `agents()` refresh if we haven't got it yet). Skips work if
    /// the form is already loaded for this agent id.
    pub(crate) fn load_settings_form(
        &mut self,
        id: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.settings_loaded_for.as_deref() == Some(id.as_str()) {
            return;
        }
        let Some(a) = self.agents.iter().find(|a| a.id == id).cloned() else {
            // Agent list not cached yet; trigger a fetch and retry once.
            self.refresh_agents(cx);
            return;
        };

        self.set_name
            .update(cx, |s, cx| s.set_value(a.name.clone(), window, cx));
        self.set_symbol
            .update(cx, |s, cx| s.set_value(a.symbol.clone(), window, cx));
        self.set_directory
            .update(cx, |s, cx| s.set_value(a.directory.clone(), window, cx));
        self.set_architecture.update(cx, |s, cx| {
            s.set_value(a.architecture.clone(), window, cx)
        });
        self.set_description.update(cx, |s, cx| {
            s.set_value(a.description.clone().unwrap_or_default(), window, cx)
        });
        self.set_parameters.update(cx, |s, cx| {
            s.set_value(a.parameters.clone().unwrap_or_default(), window, cx)
        });
        self.set_env_vars.update(cx, |s, cx| {
            s.set_value(a.env_vars.clone().unwrap_or_default(), window, cx)
        });
        self.set_config_json.update(cx, |s, cx| {
            s.set_value(a.config.clone().unwrap_or_default(), window, cx)
        });
        self.settings_loaded_for = Some(id);
    }

    pub(crate) fn save_settings(&mut self, id: String, cx: &mut Context<Self>) {
        if self.settings_saving {
            return;
        }
        let name = self.set_name.read(cx).value().to_string();
        let description = self.set_description.read(cx).value().to_string();
        let parameters = self.set_parameters.read(cx).value().to_string();
        let env_vars = self.set_env_vars.read(cx).value().to_string();
        let config_json = self.set_config_json.read(cx).value().to_string();
        // Symbol / directory / architecture are shown read-only in the
        // Settings form: the backend `UpdateAgentRequest` doesn't accept
        // them, so we don't forward them. (To change those, recreate the
        // agent.)

        let req = UpdateAgentRequest {
            name: Some(name),
            status: None,
            description: Some(description).filter(|s| !s.is_empty()),
            parameters: Some(parameters).filter(|s| !s.is_empty()),
            env_vars: Some(env_vars).filter(|s| !s.is_empty()),
            config: Some(config_json).filter(|s| !s.is_empty()),
            last_error: None,
        };

        self.settings_saving = true;
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let r = api.update_agent(&id, req).await;
            let _ = this.update(cx, |this, cx| {
                this.settings_saving = false;
                match r {
                    Ok(_) => {
                        this.status = Some(format!("settings saved: {id}").into());
                        this.refresh_agents(cx);
                    }
                    Err(e) => {
                        this.status = Some(format!("save failed: {e}").into());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn reload_agent_config(&mut self, id: String, cx: &mut Context<Self>) {
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            let r = api.reload_config(&id).await;
            let _ = this.update(cx, |this, _cx| match r {
                Ok(_) => this.status = Some(format!("reload_config sent: {id}").into()),
                Err(e) => this.status = Some(format!("reload_config failed: {e}").into()),
            });
        })
        .detach();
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
