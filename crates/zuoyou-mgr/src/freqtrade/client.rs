use std::time::Duration;

use anyhow::Context;
use reqwest::{Method, StatusCode};
use serde_json::Value;
use tracing::warn;

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct FtRestClient {
    server_url: String,
    auth: Option<(String, String)>,
    client: reqwest::Client,
    timeout: Duration,
}

#[allow(dead_code)]
impl FtRestClient {
    pub fn new(
        server_url: impl Into<String>,
        username: Option<String>,
        password: Option<String>,
        pool_connections: usize,
        _pool_maxsize: usize,
        timeout_secs: u64,
    ) -> anyhow::Result<Self> {
        let server_url = server_url.into();
        let auth = match (username, password) {
            (Some(u), Some(p)) => Some((u, p)),
            _ => None,
        };

        let client = reqwest::Client::builder()
            .pool_max_idle_per_host(pool_connections)
            .pool_idle_timeout(Some(Duration::from_secs(90)))
            .timeout(Duration::from_secs(timeout_secs))
            .build()
            .context("failed to build reqwest client")?;

        Ok(Self {
            server_url,
            auth,
            client,
            timeout: Duration::from_secs(timeout_secs),
        })
    }

    pub fn new_default(
        server_url: impl Into<String>,
        username: Option<String>,
        password: Option<String>,
    ) -> anyhow::Result<Self> {
        Self::new(server_url, username, password, 10, 10, 10)
    }

    fn api_url(&self, apipath: &str) -> String {
        format!("{}/api/v1/{}", self.server_url.trim_end_matches('/'), apipath)
    }

    async fn call(
        &self,
        method: Method,
        apipath: &str,
        params: Option<&[(&str, String)]>,
        data: Option<Value>,
    ) -> anyhow::Result<Option<Value>> {
        let url = self.api_url(apipath);

        let mut req = self
            .client
            .request(method.clone(), &url)
            .header("Accept", "application/json")
            .header("Content-Type", "application/json");

        if let Some((u, p)) = &self.auth {
            req = req.basic_auth(u, Some(p));
        }

        if let Some(p) = params {
            req = req.query(p);
        }

        if let Some(body) = data {
            req = req.json(&body);
        }

        let resp = match req.send().await {
            Ok(r) => r,
            Err(e) => {
                if e.is_connect() {
                    warn!("Connection error - could not connect to {}.", self.server_url);
                    return Ok(None);
                }
                return Err(e).context("request failed");
            }
        };

        if resp.status() == StatusCode::NO_CONTENT {
            return Ok(Some(Value::Null));
        }

        let json = resp.json::<Value>().await.context("failed to decode json")?;
        Ok(Some(json))
    }

    async fn get(
        &self,
        apipath: &str,
        params: Option<&[(&str, String)]>,
    ) -> anyhow::Result<Option<Value>> {
        self.call(Method::GET, apipath, params, None).await
    }

    #[allow(dead_code)]
    async fn delete(
        &self,
        apipath: &str,
        params: Option<&[(&str, String)]>,
    ) -> anyhow::Result<Option<Value>> {
        self.call(Method::DELETE, apipath, params, None).await
    }

    async fn post(
        &self,
        apipath: &str,
        params: Option<&[(&str, String)]>,
        data: Option<Value>,
    ) -> anyhow::Result<Option<Value>> {
        self.call(Method::POST, apipath, params, data).await
    }

    pub async fn start(&self) -> anyhow::Result<Option<Value>> {
        self.post("start", None, None).await
    }

    pub async fn stop(&self) -> anyhow::Result<Option<Value>> {
        self.post("stop", None, None).await
    }

    pub async fn stopbuy(&self) -> anyhow::Result<Option<Value>> {
        self.post("stopbuy", None, None).await
    }

    pub async fn reload_config(&self) -> anyhow::Result<Option<Value>> {
        self.post("reload_config", None, None).await
    }

    pub async fn balance(&self) -> anyhow::Result<Option<Value>> {
        self.get("balance", None).await
    }

    pub async fn count(&self) -> anyhow::Result<Option<Value>> {
        self.get("count", None).await
    }

    pub async fn entries(&self, pair: Option<&str>) -> anyhow::Result<Option<Value>> {
        let params;
        let p = if let Some(pair) = pair {
            params = [("pair", pair.to_string())];
            Some(&params[..])
        } else {
            None
        };
        self.get("entries", p).await
    }

    pub async fn exits(&self, pair: Option<&str>) -> anyhow::Result<Option<Value>> {
        let params;
        let p = if let Some(pair) = pair {
            params = [("pair", pair.to_string())];
            Some(&params[..])
        } else {
            None
        };
        self.get("exits", p).await
    }

    pub async fn mix_tags(&self, pair: Option<&str>) -> anyhow::Result<Option<Value>> {
        let params;
        let p = if let Some(pair) = pair {
            params = [("pair", pair.to_string())];
            Some(&params[..])
        } else {
            None
        };
        self.get("mix_tags", p).await
    }

    pub async fn locks(&self) -> anyhow::Result<Option<Value>> {
        self.get("locks", None).await
    }

    pub async fn delete_lock(&self, lock_id: &str) -> anyhow::Result<Option<Value>> {
        self.delete(&format!("locks/{lock_id}"), None).await
    }

    pub async fn lock_add(
        &self,
        pair: &str,
        until: &str,
        side: Option<&str>,
        reason: Option<&str>,
    ) -> anyhow::Result<Option<Value>> {
        let data = Value::Array(vec![Value::Object(
            [
                ("pair".to_string(), Value::String(pair.to_string())),
                ("until".to_string(), Value::String(until.to_string())),
                (
                    "side".to_string(),
                    Value::String(side.unwrap_or("*").to_string()),
                ),
                (
                    "reason".to_string(),
                    Value::String(reason.unwrap_or("").to_string()),
                ),
            ]
            .into_iter()
            .collect(),
        )]);

        self.post("locks", None, Some(data)).await
    }

    pub async fn daily(&self, days: Option<i64>) -> anyhow::Result<Option<Value>> {
        let params;
        let p = if let Some(days) = days {
            params = [("timescale", days.to_string())];
            Some(&params[..])
        } else {
            None
        };
        self.get("daily", p).await
    }

    pub async fn weekly(&self, weeks: Option<i64>) -> anyhow::Result<Option<Value>> {
        let params;
        let p = if let Some(weeks) = weeks {
            params = [("timescale", weeks.to_string())];
            Some(&params[..])
        } else {
            None
        };
        self.get("weekly", p).await
    }

    pub async fn monthly(&self, months: Option<i64>) -> anyhow::Result<Option<Value>> {
        let params;
        let p = if let Some(months) = months {
            params = [("timescale", months.to_string())];
            Some(&params[..])
        } else {
            None
        };
        self.get("monthly", p).await
    }

    pub async fn profit(&self) -> anyhow::Result<Option<Value>> {
        self.get("profit", None).await
    }

    pub async fn stats(&self) -> anyhow::Result<Option<Value>> {
        self.get("stats", None).await
    }

    pub async fn performance(&self) -> anyhow::Result<Option<Value>> {
        self.get("performance", None).await
    }

    pub async fn status(&self) -> anyhow::Result<Option<Value>> {
        self.get("status", None).await
    }

    pub async fn version(&self) -> anyhow::Result<Option<Value>> {
        self.get("version", None).await
    }

    pub async fn show_config(&self) -> anyhow::Result<Option<Value>> {
        self.get("show_config", None).await
    }

    pub async fn ping(&self) -> anyhow::Result<Option<Value>> {
        let configstatus = self.show_config().await?;
        let Some(cs) = configstatus else {
            return Ok(Some(serde_json::json!({"status": "not_running"})));
        };
        if cs.get("state") == Some(&Value::String("running".to_string())) {
            Ok(Some(serde_json::json!({"status": "pong"})))
        } else {
            Ok(Some(serde_json::json!({"status": "not_running"})))
        }
    }

    pub async fn logs(&self, limit: Option<i64>) -> anyhow::Result<Option<Value>> {
        if let Some(limit) = limit {
            let params = [("limit", limit.to_string())];
            self.get("logs", Some(&params)).await
        } else {
            self.get("logs", None).await
        }
    }

    pub async fn trades(
        &self,
        limit: Option<i64>,
        offset: Option<i64>,
        order_by_id: Option<bool>,
    ) -> anyhow::Result<Option<Value>> {
        let mut params: Vec<(&str, String)> = Vec::new();
        if let Some(limit) = limit {
            params.push(("limit", limit.to_string()));
        }
        if let Some(offset) = offset {
            params.push(("offset", offset.to_string()));
        }
        if let Some(false) = order_by_id {
            params.push(("order_by_id", "false".to_string()));
        }

        if params.is_empty() {
            self.get("trades", None).await
        } else {
            self.get("trades", Some(params.as_slice())).await
        }
    }

    pub async fn list_open_trades_custom_data(
        &self,
        key: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> anyhow::Result<Option<Value>> {
        let mut params = vec![("limit", limit.to_string()), ("offset", offset.to_string())];
        if let Some(key) = key {
            params.push(("key", key.to_string()));
        }
        let slice: Vec<(&str, String)> = params.iter().map(|(k, v)| (*k, v.clone())).collect();
        self.get("trades/open/custom-data", Some(&slice)).await
    }

    pub async fn list_custom_data(
        &self,
        trade_id: &str,
        key: Option<&str>,
    ) -> anyhow::Result<Option<Value>> {
        let mut params = vec![("trade_id", trade_id.to_string())];
        if let Some(key) = key {
            params.push(("key", key.to_string()));
        }
        let slice: Vec<(&str, String)> = params.iter().map(|(k, v)| (*k, v.clone())).collect();
        self.get(&format!("trades/{trade_id}/custom-data"), Some(&slice)).await
    }

    pub async fn trade(&self, trade_id: &str) -> anyhow::Result<Option<Value>> {
        self.get(&format!("trade/{trade_id}"), None).await
    }

    pub async fn delete_trade(&self, trade_id: &str) -> anyhow::Result<Option<Value>> {
        self.delete(&format!("trades/{trade_id}"), None).await
    }

    pub async fn cancel_open_order(&self, trade_id: &str) -> anyhow::Result<Option<Value>> {
        self.delete(&format!("trades/{trade_id}/open-order"), None).await
    }

    pub async fn whitelist(&self) -> anyhow::Result<Option<Value>> {
        self.get("whitelist", None).await
    }

    pub async fn blacklist(&self, add: &[String]) -> anyhow::Result<Option<Value>> {
        if add.is_empty() {
            self.get("blacklist", None).await
        } else {
            self.post(
                "blacklist",
                None,
                Some(Value::Object(
                    [(
                        "blacklist".to_string(),
                        Value::Array(add.iter().map(|s| Value::String(s.clone())).collect()),
                    )]
                    .into_iter()
                    .collect(),
                )),
            )
            .await
        }
    }

    pub async fn forcebuy(&self, pair: &str, price: Option<&str>) -> anyhow::Result<Option<Value>> {
        let mut obj = serde_json::Map::new();
        obj.insert("pair".to_string(), Value::String(pair.to_string()));
        obj.insert(
            "price".to_string(),
            price
                .map(|p| Value::String(p.to_string()))
                .unwrap_or(Value::Null),
        );
        self.post("forcebuy", None, Some(Value::Object(obj))).await
    }

    pub async fn forceenter(
        &self,
        pair: &str,
        side: &str,
        price: Option<&str>,
        order_type: Option<&str>,
        stake_amount: Option<f64>,
        leverage: Option<f64>,
        enter_tag: Option<&str>,
    ) -> anyhow::Result<Option<Value>> {
        let mut obj = serde_json::Map::new();
        obj.insert("pair".to_string(), Value::String(pair.to_string()));
        obj.insert("side".to_string(), Value::String(side.to_string()));

        if let Some(price) = price {
            obj.insert("price".to_string(), Value::String(price.to_string()));
        }
        if let Some(order_type) = order_type {
            obj.insert(
                "ordertype".to_string(),
                Value::String(order_type.to_string()),
            );
        }
        if let Some(stake_amount) = stake_amount {
            obj.insert(
                "stakeamount".to_string(),
                Value::Number(serde_json::Number::from_f64(stake_amount).unwrap()),
            );
        }
        if let Some(leverage) = leverage {
            obj.insert(
                "leverage".to_string(),
                Value::Number(serde_json::Number::from_f64(leverage).unwrap()),
            );
        }
        if let Some(enter_tag) = enter_tag {
            obj.insert(
                "entry_tag".to_string(),
                Value::String(enter_tag.to_string()),
            );
        }

        self.post("forceenter", None, Some(Value::Object(obj))).await
    }

    pub async fn forceexit(
        &self,
        tradeid: &str,
        ordertype: Option<&str>,
        amount: Option<f64>,
    ) -> anyhow::Result<Option<Value>> {
        let mut obj = serde_json::Map::new();
        obj.insert("tradeid".to_string(), Value::String(tradeid.to_string()));
        obj.insert(
            "ordertype".to_string(),
            ordertype
                .map(|o| Value::String(o.to_string()))
                .unwrap_or(Value::Null),
        );
        obj.insert(
            "amount".to_string(),
            amount
                .and_then(serde_json::Number::from_f64)
                .map(Value::Number)
                .unwrap_or(Value::Null),
        );
        self.post("forceexit", None, Some(Value::Object(obj))).await
    }

    pub async fn strategies(&self) -> anyhow::Result<Option<Value>> {
        self.get("strategies", None).await
    }

    pub async fn strategy(&self, strategy: &str) -> anyhow::Result<Option<Value>> {
        self.get(&format!("strategy/{strategy}"), None).await
    }

    pub async fn pairlists_available(&self) -> anyhow::Result<Option<Value>> {
        self.get("pairlists/available", None).await
    }

    pub async fn plot_config(&self) -> anyhow::Result<Option<Value>> {
        self.get("plot_config", None).await
    }

    pub async fn available_pairs(
        &self,
        timeframe: Option<&str>,
        stake_currency: Option<&str>,
    ) -> anyhow::Result<Option<Value>> {
        let params = [
            ("stake_currency", stake_currency.unwrap_or("").to_string()),
            ("timeframe", timeframe.unwrap_or("").to_string()),
        ];
        self.get("available_pairs", Some(&params)).await
    }

    pub async fn pair_candles(
        &self,
        pair: &str,
        timeframe: &str,
        limit: Option<i64>,
        columns: Option<Vec<String>>,
    ) -> anyhow::Result<Option<Value>> {
        let mut params = serde_json::Map::new();
        params.insert("pair".to_string(), Value::String(pair.to_string()));
        params.insert(
            "timeframe".to_string(),
            Value::String(timeframe.to_string()),
        );
        if let Some(limit) = limit {
            params.insert("limit".to_string(), Value::Number(limit.into()));
        }

        if let Some(columns) = columns {
            params.insert(
                "columns".to_string(),
                Value::Array(columns.into_iter().map(Value::String).collect()),
            );
            return self.post("pair_candles", None, Some(Value::Object(params))).await;
        }

        let mut q = Vec::new();
        q.push(("pair", pair.to_string()));
        q.push(("timeframe", timeframe.to_string()));
        if let Some(limit) = limit {
            q.push(("limit", limit.to_string()));
        }
        let slice: Vec<(&str, String)> = q.iter().map(|(k, v)| (*k, v.clone())).collect();
        self.get("pair_candles", Some(&slice)).await
    }

    pub async fn pair_history(
        &self,
        pair: &str,
        timeframe: &str,
        strategy: &str,
        timerange: Option<&str>,
        freqaimodel: Option<&str>,
    ) -> anyhow::Result<Option<Value>> {
        let params = [
            ("pair", pair.to_string()),
            ("timeframe", timeframe.to_string()),
            ("strategy", strategy.to_string()),
            ("freqaimodel", freqaimodel.unwrap_or("").to_string()),
            ("timerange", timerange.unwrap_or("").to_string()),
        ];
        self.get("pair_history", Some(&params)).await
    }

    pub async fn sysinfo(&self) -> anyhow::Result<Option<Value>> {
        self.get("sysinfo", None).await
    }

    pub async fn health(&self) -> anyhow::Result<Option<Value>> {
        self.get("health", None).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_url_builds_expected_path() {
        let c = FtRestClient {
            server_url: "http://127.0.0.1:8080/".to_string(),
            auth: None,
            client: reqwest::Client::new(),
            timeout: Duration::from_secs(10),
        };
        assert_eq!(c.api_url("health"), "http://127.0.0.1:8080/api/v1/health");
    }

    #[tokio::test]
    async fn connection_error_returns_none() {
        let c = FtRestClient::new_default("http://127.0.0.1:1", None, None).unwrap();
        let res = c.health().await.unwrap();
        assert!(res.is_none());
    }
}
