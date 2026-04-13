use std::collections::HashMap;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use axum::http::StatusCode;
use serde::Serialize;
use sqlx::SqlitePool;
use tokio::process::Child;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tokio::time::sleep;
use tracing::{info, warn};

use crate::db;
use crate::models::{TradingAgent, UpdateAgentRequest};

pub mod client;

pub use client::FtRestClient;

#[derive(Debug, Clone, Serialize)]
pub struct FreqtradeStatus {
    pub agent_id: String,
    pub running: bool,
    pub pid: Option<u32>,
    pub exit_code: Option<i32>,
    pub api_healthy: Option<bool>,
    pub api_status: Option<String>,
    pub last_error: Option<String>,
}

struct AgentProcess {
    child: Mutex<Option<Child>>,
    monitor: Mutex<Option<JoinHandle<()>>>,
    last_error: Mutex<Option<String>>,
}

impl AgentProcess {
    fn new(child: Child, monitor: JoinHandle<()>) -> Self {
        Self {
            child: Mutex::new(Some(child)),
            monitor: Mutex::new(Some(monitor)),
            last_error: Mutex::new(None),
        }
    }
}

#[derive(Clone)]
pub struct FreqtradeLauncher {
    processes: Arc<Mutex<HashMap<String, Arc<AgentProcess>>>>,
    monitor_interval: Duration,
}

impl FreqtradeLauncher {
    pub fn new(monitor_interval: Duration) -> Self {
        Self {
            processes: Arc::new(Mutex::new(HashMap::new())),
            monitor_interval,
        }
    }

    pub async fn start_agent(
        &self,
        pool: &SqlitePool,
        agent_id: &str,
    ) -> Result<FreqtradeStatus, (StatusCode, String)> {
        let agent = db::get_agent_by_id(pool, agent_id)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
            .ok_or_else(|| (StatusCode::NOT_FOUND, "Agent not found".to_string()))?;

        if agent.architecture != "freqtrade" {
            return Err((
                StatusCode::BAD_REQUEST,
                "Agent is not a freqtrade agent".to_string(),
            ));
        }

        {
            let processes = self.processes.lock().await;
            if processes.contains_key(agent_id) {
                return self.status(pool, agent_id).await;
            }
        }

        let (cmd, args) = build_command(&agent)?;
        let mut command = tokio::process::Command::new(cmd);
        command.args(args);
        command.current_dir(&agent.directory);

        for (k, v) in parse_env_vars(agent.env_vars.as_deref()) {
            command.env(k, v);
        }

        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let child = command.spawn().map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to start freqtrade: {e}"),
            )
        })?;

        let pid = child.id();

        db::update_agent(
            pool,
            agent_id,
            UpdateAgentRequest {
                name: None,
                status: Some("running".to_string()),
                description: None,
                parameters: None,
                env_vars: None,
                config: None,
                last_error: Some("".to_string()),
            },
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        let agent_id_s = agent_id.to_string();
        let pool_c = pool.clone();
        let monitor_interval = self.monitor_interval;
        let processes = self.processes.clone();
        let config_for_api = agent.config.clone();

        let monitor = tokio::spawn(async move {
            monitor_loop(&pool_c, &agent_id_s, config_for_api, processes, monitor_interval).await;
        });

        let ap = Arc::new(AgentProcess::new(child, monitor));
        self.processes
            .lock()
            .await
            .insert(agent_id.to_string(), ap);

        Ok(FreqtradeStatus {
            agent_id: agent_id.to_string(),
            running: true,
            pid,
            exit_code: None,
            api_healthy: None,
            api_status: None,
            last_error: None,
        })
    }

    pub async fn stop_agent(
        &self,
        pool: &SqlitePool,
        agent_id: &str,
    ) -> Result<FreqtradeStatus, (StatusCode, String)> {
        let ap = {
            let mut processes = self.processes.lock().await;
            processes.remove(agent_id)
        };

        if let Some(ap) = ap {
            if let Some(h) = ap.monitor.lock().await.take() {
                h.abort();
            }

            if let Some(mut child) = ap.child.lock().await.take() {
                let _ = child.kill().await;
                let _ = child.wait().await;
            }

            db::update_agent(
                pool,
                agent_id,
                UpdateAgentRequest {
                    name: None,
                    status: Some("stopped".to_string()),
                    description: None,
                    parameters: None,
                    env_vars: None,
                    config: None,
                    last_error: None,
                },
            )
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
        }

        self.status(pool, agent_id).await
    }

    pub async fn status(
        &self,
        pool: &SqlitePool,
        agent_id: &str,
    ) -> Result<FreqtradeStatus, (StatusCode, String)> {
        let agent = db::get_agent_by_id(pool, agent_id)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
            .ok_or_else(|| (StatusCode::NOT_FOUND, "Agent not found".to_string()))?;

        let ap = { self.processes.lock().await.get(agent_id).cloned() };

        let (running, pid, exit_code, last_error) = if let Some(ap) = ap {
            let mut child_guard = ap.child.lock().await;
            let mut child = child_guard.take();

            let res = if let Some(ref mut c) = child {
                match c.try_wait() {
                    Ok(Some(status)) => {
                        let code = status.code();
                        let err = ap.last_error.lock().await.clone();
                        (false, c.id(), code, err)
                    }
                    Ok(None) => {
                        let err = ap.last_error.lock().await.clone();
                        (true, c.id(), None, err)
                    }
                    Err(e) => {
                        let err = Some(format!("try_wait failed: {e}"));
                        *ap.last_error.lock().await = err.clone();
                        (true, c.id(), None, err)
                    }
                }
            } else {
                let err = ap.last_error.lock().await.clone();
                (false, None, None, err)
            };

            if res.0 {
                *child_guard = child;
            }
            res
        } else {
            (agent.status == "running", None, None, agent.last_error.clone())
        };

        Ok(FreqtradeStatus {
            agent_id: agent_id.to_string(),
            running,
            pid,
            exit_code,
            api_healthy: None,
            api_status: None,
            last_error,
        })
    }
}

async fn monitor_loop(
    pool: &SqlitePool,
    agent_id: &str,
    config: Option<String>,
    processes: Arc<Mutex<HashMap<String, Arc<AgentProcess>>>>,
    interval: Duration,
) {
    loop {
        sleep(interval).await;

        let ap = { processes.lock().await.get(agent_id).cloned() };
        let Some(ap) = ap else {
            return;
        };

        let exited = {
            let mut child_guard = ap.child.lock().await;
            if let Some(child) = child_guard.as_mut() {
                match child.try_wait() {
                    Ok(Some(status)) => {
                        let msg = format!("freqtrade exited: {status}");
                        *ap.last_error.lock().await = Some(msg.clone());
                        *child_guard = None;
                        Some(msg)
                    }
                    Ok(None) => None,
                    Err(e) => {
                        let msg = format!("freqtrade try_wait error: {e}");
                        *ap.last_error.lock().await = Some(msg.clone());
                        None
                    }
                }
            } else {
                Some("freqtrade not running".to_string())
            }
        };

        if let Some(msg) = exited {
            let _ = db::update_agent(
                pool,
                agent_id,
                UpdateAgentRequest {
                    name: None,
                    status: Some("error".to_string()),
                    description: None,
                    parameters: None,
                    env_vars: None,
                    config: None,
                    last_error: Some(msg),
                },
            )
            .await;
            warn!("agent {} entered error state", agent_id);
            return;
        }

        if let Some((server_url, username, password)) = parse_api_config(config.as_deref()) {
            match FtRestClient::new_default(server_url, username, password) {
                Ok(client) => {
                    let health = client.health().await.ok().flatten();
                    if health.is_none() {
                        let msg = "freqtrade api not reachable".to_string();
                        *ap.last_error.lock().await = Some(msg.clone());
                        let _ = db::update_agent(
                            pool,
                            agent_id,
                            UpdateAgentRequest {
                                name: None,
                                status: Some("running".to_string()),
                                description: None,
                                parameters: None,
                                env_vars: None,
                                config: None,
                                last_error: Some(msg),
                            },
                        )
                        .await;
                    } else {
                        let _ = db::update_agent(
                            pool,
                            agent_id,
                            UpdateAgentRequest {
                                name: None,
                                status: Some("running".to_string()),
                                description: None,
                                parameters: None,
                                env_vars: None,
                                config: None,
                                last_error: Some("".to_string()),
                            },
                        )
                        .await;
                    }
                }
                Err(e) => {
                    let msg = format!("failed to create ft client: {e}");
                    *ap.last_error.lock().await = Some(msg.clone());
                    let _ = db::update_agent(
                        pool,
                        agent_id,
                        UpdateAgentRequest {
                            name: None,
                            status: Some("running".to_string()),
                            description: None,
                            parameters: None,
                            env_vars: None,
                            config: None,
                            last_error: Some(msg),
                        },
                    )
                    .await;
                }
            }
        }

        info!("freqtrade monitor tick for agent {}", agent_id);
    }
}

fn build_command(agent: &TradingAgent) -> Result<(String, Vec<String>), (StatusCode, String)> {
    let runtime = agent
        .runtime
        .clone()
        .unwrap_or_else(|| "freqtrade".to_string());

    let mut args = Vec::new();

    if let Some(params) = agent.parameters.as_deref() {
        match shlex::split(params) {
            Some(v) => args.extend(v),
            None => {
                return Err((
                    StatusCode::BAD_REQUEST,
                    "Failed to parse parameters".to_string(),
                ))
            }
        }
    }

    if let Some(cfg) = agent.config.as_deref()
        && let Ok(v) = serde_json::from_str::<serde_json::Value>(cfg)
            && let Some(path) = v.get("config_path").and_then(|x| x.as_str()) {
                args.push("-c".to_string());
                args.push(path.to_string());
            }

    Ok((runtime, args))
}

fn parse_env_vars(env_vars: Option<&str>) -> Vec<(String, String)> {
    let Some(s) = env_vars else {
        return Vec::new();
    };

    if let Ok(map) = serde_json::from_str::<HashMap<String, String>>(s) {
        return map.into_iter().collect();
    }

    s.lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() {
                return None;
            }
            let (k, v) = line.split_once('=')?;
            Some((k.trim().to_string(), v.trim().to_string()))
        })
        .collect()
}

fn parse_api_config(config: Option<&str>) -> Option<(String, Option<String>, Option<String>)> {
    let cfg = config?;
    let v: serde_json::Value = serde_json::from_str(cfg).ok()?;

    let server_url = v.get("server_url")?.as_str()?.to_string();
    let username = v
        .get("username")
        .and_then(|x| x.as_str())
        .map(|s| s.to_string());
    let password = v
        .get("password")
        .and_then(|x| x.as_str())
        .map(|s| s.to_string());
    Some((server_url, username, password))
}
