//! Persist the login token to disk so the console doesn't re-prompt every run.
//!
//! Stored at `$XDG_CONFIG_HOME/zuoyou-console/session.json`
//! (falling back to `$HOME/.config/zuoyou-console/session.json`).

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub backend: String,
    pub token: String,
}

fn config_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("zuoyou-console").join("session.json"))
}

pub fn load() -> Option<Session> {
    let path = config_path()?;
    let bytes = std::fs::read(&path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn save(s: &Session) -> Result<()> {
    let path = config_path().context("no config dir available")?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let bytes = serde_json::to_vec_pretty(s)?;
    std::fs::write(&path, bytes)?;
    // Best-effort chmod 600 so other users on the box can't read the token.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn clear() {
    if let Some(path) = config_path() {
        let _ = std::fs::remove_file(path);
    }
}
