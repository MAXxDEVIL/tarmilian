//! `version --check` and the cached update line in `status`.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use serde_json::Value;
use tempfile::TempDir;

struct Home {
    temp: TempDir,
}

impl Home {
    fn new() -> Self {
        Self {
            temp: TempDir::new().unwrap(),
        }
    }

    fn path(&self) -> &Path {
        self.temp.path()
    }

    fn state(&self, name: &str) -> PathBuf {
        self.path().join(".local/state").join(name)
    }

    fn cli(&self) -> Command {
        let mut command = Command::cargo_bin("tarmilian").unwrap();
        command
            .env("HOME", self.path())
            .env("XDG_CONFIG_HOME", self.path().join(".config"))
            .env("XDG_STATE_HOME", self.path().join(".local/state"))
            .env("XDG_DATA_HOME", self.path().join(".local/share"))
            .env("XDG_CACHE_HOME", self.path().join(".cache"))
            .env("XDG_CURRENT_DESKTOP", "Hyprland")
            .env_remove("KDE_FULL_SESSION");
        command
    }

    fn fake_tool(&self, name: &str, body: &str) -> PathBuf {
        let bin = self.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        let path = bin.join(name);
        fs::write(&path, body).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    fn with_fake_tools(&self) -> String {
        let bin = self.path().join("bin");
        format!(
            "{}:{}",
            bin.display(),
            std::env::var("PATH").unwrap_or_default()
        )
    }
}

#[test]
fn version_json_is_offline_and_reports_unchecked() {
    let home = Home::new();
    let output = home.cli().args(["version", "--json"]).output().unwrap();
    assert!(output.status.success());

    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["name"], "tarmilian");
    assert_eq!(report["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(report["update"]["current"], env!("CARGO_PKG_VERSION"));
    assert_eq!(report["update"]["source"], "unchecked");
    assert!(report["update"]["latest"].is_null());
    assert!(!home.state("tarmilian/update-check.json").exists());
}

#[test]
fn version_check_uses_the_network_then_status_reads_the_cache() {
    let home = Home::new();
    home.fake_tool(
        "curl",
        "#!/bin/sh\ncat <<'JSON'\n{\"tag_name\":\"v99.0.0\",\"html_url\":\"https://example.test/tarmilian-99\"}\nJSON\n",
    );

    let output = home
        .cli()
        .env("PATH", home.with_fake_tools())
        .args(["version", "--check", "--json"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["update"]["latest"], "99.0.0");
    assert_eq!(report["update"]["update_available"], true);
    assert_eq!(report["update"]["source"], "network");
    assert_eq!(report["update"]["url"], "https://example.test/tarmilian-99");

    let cache = home.state("tarmilian/update-check.json");
    assert!(cache.is_file());
    let cached: Value = serde_json::from_str(&fs::read_to_string(&cache).unwrap()).unwrap();
    assert_eq!(cached["latest"], "99.0.0");

    // `status` must not run curl; it reads the cache written above.
    let output = home
        .cli()
        .env("PATH", home.with_fake_tools())
        .args(["status", "--json"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let status: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(status["update"]["latest"], "99.0.0");
    assert_eq!(status["update"]["source"], "cache");
    assert_eq!(status["update"]["update_available"], true);
}

#[test]
fn a_failed_check_exits_2_and_still_prints_json() {
    let home = Home::new();
    for tool in ["curl", "wget"] {
        home.fake_tool(tool, "#!/bin/sh\necho 'network down' >&2\nexit 7\n");
    }

    let output = home
        .cli()
        .env("PATH", home.with_fake_tools())
        .args(["version", "--check", "--json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));

    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["version"], env!("CARGO_PKG_VERSION"));
    assert!(
        report["error"]
            .as_str()
            .unwrap_or_default()
            .contains("network down"),
        "unexpected error: {report}"
    );
    assert!(!home.state("tarmilian/update-check.json").exists());
}
