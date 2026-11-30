//! XDG paths and platform locations.

use std::env;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Paths {
    pub home: PathBuf,
    pub config: PathBuf,
    pub state: PathBuf,
    pub data: PathBuf,
    pub cache: PathBuf,
}

fn env_path(key: &str, fallback: PathBuf) -> PathBuf {
    env::var_os(key)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or(fallback)
}

impl Paths {
    pub fn detect() -> Self {
        let home = env::var_os("HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        Self::with_home(home)
    }

    pub fn with_home(home: impl Into<PathBuf>) -> Self {
        let home = home.into();
        let config = env_path("XDG_CONFIG_HOME", home.join(".config"));
        let state = env_path("XDG_STATE_HOME", home.join(".local/state"));
        let data = env_path("XDG_DATA_HOME", home.join(".local/share"));
        let cache = env_path("XDG_CACHE_HOME", home.join(".cache"));
        Self {
            home,
            config,
            state,
            data,
            cache,
        }
    }

    /// Test helper: a fixed root for every XDG directory.
    pub fn with_root(root: impl Into<PathBuf>) -> Self {
        let root = root.into();
        Self {
            home: root.clone(),
            config: root.join("config"),
            state: root.join("state"),
            data: root.join("data"),
            cache: root.join("cache"),
        }
    }

    pub fn tarmilian_config_dir(&self) -> PathBuf {
        self.config.join("tarmilian")
    }

    pub fn config_file(&self) -> PathBuf {
        self.tarmilian_config_dir().join("config.toml")
    }

    pub fn templates_dir(&self) -> PathBuf {
        self.tarmilian_config_dir().join("templates")
    }

    pub fn state_dir(&self) -> PathBuf {
        self.state.join("tarmilian")
    }

    pub fn current_dir(&self) -> PathBuf {
        self.state_dir().join("current")
    }

    pub fn backups_dir(&self) -> PathBuf {
        self.state_dir().join("backups")
    }

    pub fn manifest_file(&self) -> PathBuf {
        self.state_dir().join("manifest.json")
    }

    pub fn log_file(&self) -> PathBuf {
        self.state_dir().join("tarmilian.log")
    }

    pub fn update_cache_file(&self) -> PathBuf {
        self.state_dir().join("update-check.json")
    }

    pub fn omarchy_state_dir(&self) -> PathBuf {
        self.state.join("omarchy/current")
    }

    pub fn omarchy_colors(&self) -> PathBuf {
        self.omarchy_state_dir().join("theme/colors.toml")
    }

    pub fn omarchy_theme_name(&self) -> Option<String> {
        std::fs::read_to_string(self.omarchy_state_dir().join("theme.name"))
            .ok()
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty())
    }

    pub fn omarchy_templates_dir(&self) -> PathBuf {
        self.config.join("omarchy/themed")
    }

    pub fn omarchy_hooks_dir(&self) -> PathBuf {
        self.config.join("omarchy/hooks/theme-set.d")
    }

    pub fn wallust_palette(&self) -> PathBuf {
        self.cache.join("wallust/colors.json")
    }

    pub fn wallust_config(&self) -> PathBuf {
        self.config.join("wallust/wallust.toml")
    }

    pub fn pywal_palette(&self) -> PathBuf {
        self.cache.join("wal/colors.json")
    }

    pub fn flavours_dir(&self) -> PathBuf {
        self.data.join("flavours")
    }

    pub fn kdeglobals(&self) -> PathBuf {
        self.config.join("kdeglobals")
    }

    pub fn konsolerc(&self) -> PathBuf {
        self.config.join("konsolerc")
    }

    pub fn konsole_user_dir(&self) -> PathBuf {
        self.data.join("konsole")
    }

    pub fn systemd_user_dir(&self) -> PathBuf {
        self.config.join("systemd/user")
    }

    /// Expand a leading `~` or `~/` against the home directory.
    pub fn expand(&self, value: &str) -> PathBuf {
        if value == "~" {
            return self.home.clone();
        }
        if let Some(rest) = value.strip_prefix("~/") {
            return self.home.join(rest);
        }
        PathBuf::from(value)
    }

    /// Expand and resolve relative paths against a base directory.
    pub fn resolve(&self, value: &str, base: &Path) -> PathBuf {
        let expanded = self.expand(value);
        if expanded.is_absolute() {
            expanded
        } else {
            base.join(expanded)
        }
    }
}
