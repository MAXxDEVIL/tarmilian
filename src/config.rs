//! `~/.config/tarmilian/config.toml`, entirely optional.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::paths::Paths;

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct Config {
    pub version: u32,
    pub provider: Option<String>,
    pub colors: Option<String>,
    pub accent: Option<String>,
    pub apply: ApplyConfig,
    pub watch: WatchConfig,
    pub apps: AppsConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            provider: None,
            colors: None,
            accent: None,
            apply: ApplyConfig::default(),
            watch: WatchConfig::default(),
            apps: AppsConfig::default(),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct ApplyConfig {
    /// `link` or `copy`.
    pub mode: String,
}

impl Default for ApplyConfig {
    fn default() -> Self {
        Self {
            mode: "link".to_string(),
        }
    }
}

impl ApplyConfig {
    pub fn copy(&self) -> bool {
        self.mode.eq_ignore_ascii_case("copy")
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct WatchConfig {
    pub interval_ms: u64,
}

impl Default for WatchConfig {
    fn default() -> Self {
        Self { interval_ms: 750 }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct AppsConfig {
    pub starship: AppConfig,
    pub fastfetch: AppConfig,
    pub extra: Vec<ExtraApp>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub enabled: Option<bool>,
    pub template: Option<String>,
    pub target: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ExtraApp {
    pub name: String,
    pub template: String,
    pub target: String,
    #[serde(default)]
    pub enabled: Option<bool>,
}

impl ExtraApp {
    pub fn enabled(&self) -> bool {
        self.enabled.unwrap_or(true)
    }
}

impl AppConfig {
    pub fn enabled(&self) -> bool {
        self.enabled.unwrap_or(true)
    }
}

impl Config {
    /// Load from the default config file, or an explicit path.
    pub fn load(paths: &Paths, explicit: Option<&Path>) -> Result<Self> {
        let path = explicit
            .map(Path::to_path_buf)
            .unwrap_or_else(|| paths.config_file());
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = fs::read_to_string(&path)
            .with_context(|| format!("failed to read config {}", path.display()))?;
        let mut config: Config = toml::from_str(&text)
            .with_context(|| format!("failed to parse config {}", path.display()))?;
        if config.version > 1 {
            anyhow::bail!(
                "config version {} is newer than this build supports (1)",
                config.version
            );
        }
        if config.apply.mode.is_empty() {
            config.apply.mode = "link".into();
        }
        Ok(config)
    }

    pub fn colors_path(&self, paths: &Paths) -> Option<PathBuf> {
        self.colors.as_deref().map(|value| paths.expand(value))
    }
}
