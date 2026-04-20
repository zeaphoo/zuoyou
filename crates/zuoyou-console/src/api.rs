//! Thin async HTTP client for the `zuoyou-mgr` REST API.
//!
//! `reqwest` (async) requires a Tokio reactor, but GPUI's async runtime is not
//! Tokio. We therefore keep a dedicated multi-thread Tokio runtime alive for
//! the whole process and tunnel every request through `Handle::spawn`, then
//! `.await` the resulting `JoinHandle` from the GPUI task. This works because
//! `JoinHandle` is a plain `Future` that gets woken by the Tokio runtime.

use anyhow::{anyhow, Result};
use reqwest::Client;
use std::sync::{Arc, OnceLock};
use tokio::runtime::{Handle, Runtime};

use crate::models::*;

static TOKIO_RT: OnceLock<Runtime> = OnceLock::new();

fn tokio_handle() -> Handle {
    TOKIO_RT
        .get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .thread_name("zuoyou-console-tokio")
                .build()
                .expect("failed to build tokio runtime")
        })
        .handle()
        .clone()
}

/// Spawn `fut` on the dedicated Tokio runtime and await its completion from
/// the caller's executor (GPUI's). Any `JoinError` is flattened into an
/// `anyhow::Error`.
async fn run_on_tokio<F, T>(fut: F) -> Result<T>
where
    F: std::future::Future<Output = Result<T>> + Send + 'static,
    T: Send + 'static,
{
    tokio_handle()
        .spawn(fut)
        .await
        .map_err(|e| anyhow!("tokio join error: {e}"))?
}

#[derive(Clone)]
pub struct ApiClient {
    inner: Arc<Inner>,
}

struct Inner {
    base: String,
    http: Client,
    token: parking_lot::RwLock<Option<String>>,
}

impl ApiClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        // Force-initialize the Tokio runtime eagerly so later async calls can
        // reuse its `Handle`.
        let _ = tokio_handle();

        let http = Client::builder()
            .user_agent("zuoyou-console/0.1")
            .build()
            .expect("failed to build reqwest client");

        Self {
            inner: Arc::new(Inner {
                base: base_url.into().trim_end_matches('/').to_string(),
                http,
                token: parking_lot::RwLock::new(None),
            }),
        }
    }

    pub fn base_url(&self) -> &str {
        &self.inner.base
    }

    pub fn set_token(&self, token: Option<String>) {
        *self.inner.token.write() = token;
    }

    #[allow(dead_code)]
    pub fn token(&self) -> Option<String> {
        self.inner.token.read().clone()
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.inner.base, path)
    }

    fn auth(&self, req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        if let Some(tok) = self.inner.token.read().clone() {
            req.bearer_auth(tok)
        } else {
            req
        }
    }

    pub async fn login(&self, username: &str, password: &str) -> Result<LoginResponse> {
        let http = self.inner.http.clone();
        let url = self.url("/api/auth/login");
        let body = serde_json::json!({ "username": username, "password": password });
        let resp: LoginResponse = run_on_tokio(async move {
            let res = http.post(url).json(&body).send().await?;
            if !res.status().is_success() {
                let status = res.status();
                let text = res.text().await.unwrap_or_default();
                return Err(anyhow!("login failed: {status} {text}"));
            }
            Ok(res.json::<LoginResponse>().await?)
        })
        .await?;
        self.set_token(Some(resp.token.clone()));
        Ok(resp)
    }

    pub async fn me(&self) -> Result<UserInfo> {
        let req = self.auth(self.inner.http.get(self.url("/api/auth/me")));
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn dashboard(&self) -> Result<DashboardData> {
        let req = self.auth(self.inner.http.get(self.url("/api/dashboard")));
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn agents(&self) -> Result<Vec<TradingAgent>> {
        let req = self.auth(self.inner.http.get(self.url("/api/agents")));
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn trades(&self) -> Result<Vec<TradeRecord>> {
        let req = self.auth(self.inner.http.get(self.url("/api/trades")));
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn create_agent(&self, req: CreateAgentRequest) -> Result<TradingAgent> {
        let request = self.auth(self.inner.http.post(self.url("/api/agents")).json(&req));
        run_on_tokio(async move {
            let res = request.send().await?;
            if !res.status().is_success() {
                let status = res.status();
                let text = res.text().await.unwrap_or_default();
                return Err(anyhow!("create agent failed: {status} {text}"));
            }
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn update_agent(
        &self,
        id: &str,
        req: UpdateAgentRequest,
    ) -> Result<TradingAgent> {
        let request = self.auth(
            self.inner
                .http
                .put(self.url(&format!("/api/agents/{id}")))
                .json(&req),
        );
        run_on_tokio(async move {
            let res = request.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn delete_agent(&self, id: &str) -> Result<()> {
        let request = self.auth(
            self.inner
                .http
                .delete(self.url(&format!("/api/agents/{id}"))),
        );
        run_on_tokio(async move {
            let res = request.send().await?;
            if !res.status().is_success() {
                let status = res.status();
                let text = res.text().await.unwrap_or_default();
                return Err(anyhow!("delete agent failed: {status} {text}"));
            }
            Ok(())
        })
        .await
    }

    pub async fn fetch_logs(&self, id: &str, limit: i64) -> Result<serde_json::Value> {
        let req = self.auth(
            self.inner
                .http
                .get(self.url(&format!("/api/agents/{id}/logs")))
                .query(&[("limit", limit)]),
        );
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn fetch_open_trades(&self, id: &str) -> Result<serde_json::Value> {
        let req = self.auth(
            self.inner
                .http
                .get(self.url(&format!("/api/agents/{id}/open_trades"))),
        );
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn fetch_balance(&self, id: &str) -> Result<serde_json::Value> {
        let req = self.auth(
            self.inner
                .http
                .get(self.url(&format!("/api/agents/{id}/balance"))),
        );
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn fetch_profit(&self, id: &str) -> Result<serde_json::Value> {
        let req = self.auth(
            self.inner
                .http
                .get(self.url(&format!("/api/agents/{id}/profit"))),
        );
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn start_agent(&self, id: &str) -> Result<FreqtradeStatus> {
        let req = self.auth(
            self.inner
                .http
                .post(self.url(&format!("/api/agents/{id}/freqtrade/start"))),
        );
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn stop_agent(&self, id: &str) -> Result<FreqtradeStatus> {
        let req = self.auth(
            self.inner
                .http
                .post(self.url(&format!("/api/agents/{id}/freqtrade/stop"))),
        );
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn fetch_closed_trades(
        &self,
        id: &str,
        limit: i64,
    ) -> Result<serde_json::Value> {
        let req = self.auth(
            self.inner
                .http
                .get(self.url(&format!("/api/agents/{id}/closed_trades")))
                .query(&[("limit", limit)]),
        );
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn force_exit(&self, id: &str, trade_id: &str) -> Result<serde_json::Value> {
        let body = serde_json::json!({ "trade_id": trade_id });
        let req = self.auth(
            self.inner
                .http
                .post(self.url(&format!("/api/agents/{id}/forceexit")))
                .json(&body),
        );
        run_on_tokio(async move {
            let res = req.send().await?;
            if !res.status().is_success() {
                let status = res.status();
                let text = res.text().await.unwrap_or_default();
                return Err(anyhow!("forceexit failed: {status} {text}"));
            }
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn fetch_performance(&self, id: &str) -> Result<serde_json::Value> {
        let req = self.auth(
            self.inner
                .http
                .get(self.url(&format!("/api/agents/{id}/ft_performance"))),
        );
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn fetch_whitelist(&self, id: &str) -> Result<serde_json::Value> {
        let req = self.auth(
            self.inner
                .http
                .get(self.url(&format!("/api/agents/{id}/whitelist"))),
        );
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn fetch_show_config(&self, id: &str) -> Result<serde_json::Value> {
        let req = self.auth(
            self.inner
                .http
                .get(self.url(&format!("/api/agents/{id}/show_config"))),
        );
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn reload_config(&self, id: &str) -> Result<serde_json::Value> {
        let req = self.auth(
            self.inner
                .http
                .post(self.url(&format!("/api/agents/{id}/reload_config"))),
        );
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }

    pub async fn fetch_pair_candles(
        &self,
        id: &str,
        pair: &str,
        timeframe: &str,
        limit: i64,
    ) -> Result<serde_json::Value> {
        let req = self.auth(
            self.inner
                .http
                .get(self.url(&format!("/api/agents/{id}/pair_candles")))
                .query(&[
                    ("pair", pair.to_string()),
                    ("timeframe", timeframe.to_string()),
                    ("limit", limit.to_string()),
                ]),
        );
        run_on_tokio(async move {
            let res = req.send().await?.error_for_status()?;
            Ok(res.json().await?)
        })
        .await
    }
}
