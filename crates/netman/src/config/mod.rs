// SPDX-License-Identifier: GPL-3.0-only

//! TOML configuration file loading.
//!
//! This module only reads and deserializes a file.  It applies no precedence
//! rules and performs no merging — that is `settings`' responsibility.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Raw configuration values from a TOML file.
///
/// All fields are `Option` so that any subset of the file may be omitted;
/// `settings::resolve` supplies defaults for anything left unset.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileConfig {
    /// `[log]`.
    #[serde(default)]
    pub log: LogConfig,
    /// `[ui]`.
    #[serde(default)]
    pub ui: UiConfig,
    /// `[network]`.
    #[serde(default)]
    pub network: NetworkConfig,
}

/// `[log]`: where and how much netman logs.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LogConfig {
    /// Minimum log level: "error", "warn", "info", "debug", "trace".
    pub level: Option<String>,
    /// Path for log output; stderr when absent.
    pub file: Option<PathBuf>,
}

/// `[ui]`: the terminal interface.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiConfig {
    /// Fallback refresh interval in milliseconds (D-Bus signals drive live updates).
    pub tick_rate: Option<u64>,
    /// Show the detail panel on startup.
    pub show_detail: Option<bool>,
    /// Number of rows in the connection list before scrolling.
    pub list_height: Option<u16>,
}

/// `[network]`: background scanning.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetworkConfig {
    /// Enable periodic Wi-Fi scan requests.
    pub auto_scan: Option<bool>,
    /// Interval between automatic scans in seconds.
    pub scan_interval: Option<u64>,
}

impl FileConfig {
    /// Reject values the application can't run with.
    pub fn validate(&self) -> Result<()> {
        if self.ui.tick_rate == Some(0) {
            anyhow::bail!("ui.tick_rate must be at least 1 (milliseconds)");
        }
        Ok(())
    }
}

/// Load the configuration file at `path` (or the XDG default location when
/// `path` is `None`).  Returns `None` when no file is found.
pub fn load(path: Option<&Path>) -> Result<Option<FileConfig>> {
    let resolved = match path {
        Some(p) => Some(p.to_owned()),
        None => xdg_default_path(),
    };

    let Some(file) = resolved else {
        return Ok(None);
    };

    if !file.exists() {
        debug!(path = %file.display(), "config file not found — using defaults");
        return Ok(None);
    }

    debug!(path = %file.display(), "loading config file");
    let raw = std::fs::read_to_string(&file)
        .with_context(|| format!("reading config file {}", file.display()))?;
    let cfg: FileConfig =
        toml::from_str(&raw).with_context(|| format!("parsing config file {}", file.display()))?;
    cfg.validate()
        .with_context(|| format!("checking config file {}", file.display()))?;
    Ok(Some(cfg))
}

fn xdg_default_path() -> Option<PathBuf> {
    default_path_from(
        std::env::var("XDG_CONFIG_HOME").ok(),
        std::env::var("HOME").ok(),
    )
}

/// `$XDG_CONFIG_HOME/netman/config.toml`, else `$HOME/.config/netman/config.toml`.
fn default_path_from(xdg_config_home: Option<String>, home: Option<String>) -> Option<PathBuf> {
    let base = xdg_config_home
        .map(PathBuf::from)
        .or_else(|| home.map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("netman").join("config.toml"))
}

#[cfg(test)]
mod tests;
