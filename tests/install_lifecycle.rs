//! End-to-end install/apply/uninstall against a fake HOME.

use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use tempfile::TempDir;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

struct Home {
    temp: TempDir,
}

impl Home {
    fn new() -> Self {
        let temp = TempDir::new().unwrap();
        let home = temp.path();
        let theme = home.join(".local/state/omarchy/current/theme");
        fs::create_dir_all(&theme).unwrap();
        fs::create_dir_all(home.join(".config")).unwrap();
        fs::copy(
            fixture("omarchy-red-monarch.toml"),
            theme.join("colors.toml"),
        )
        .unwrap();
        fs::write(theme.parent().unwrap().join("theme.name"), "Red Monarch\n").unwrap();
        Self { temp }
    }

    fn path(&self) -> &Path {
        self.temp.path()
    }

    fn config(&self, name: &str) -> PathBuf {
        self.path().join(".config").join(name)
    }

    fn state(&self, name: &str) -> PathBuf {
        self.path().join(".local/state").join(name)
    }

    fn generated(&self) -> PathBuf {
        self.state("tarmilian/current/starship/starship.toml")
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
}

fn assert_symlink_to(target: &Path, expected: &Path) {
    let meta = fs::symlink_metadata(target).unwrap();
    assert!(
        meta.file_type().is_symlink(),
        "{} is not a symlink",
        target.display()
    );
    assert_eq!(fs::read_link(target).unwrap(), expected);
}

fn backup_contents(home: &Home) -> String {
    let root = home.state("tarmilian/backups");
    let mut found = Vec::new();
    for entry in fs::read_dir(root).unwrap().flatten() {
        for file in fs::read_dir(entry.path()).unwrap().flatten() {
            let name = file.file_name();
            if name.to_string_lossy().starts_with("starship-") {
                found.push(file.path());
            }
        }
    }
    assert_eq!(
        found.len(),
        1,
        "expected one starship backup, got {found:?}"
    );
    fs::read_to_string(&found[0]).unwrap()
}

#[test]
fn install_links_backs_up_and_uninstalls() {
    let home = Home::new();
    fs::write(home.config("starship.toml"), "old = true\n").unwrap();

    home.cli()
        .args(["install", "--app", "starship", "--no-hook"])
        .assert()
        .success();

    let target = home.config("starship.toml");
    assert_symlink_to(&target, &home.generated());
    assert!(home.generated().is_file());
    let rendered = fs::read_to_string(home.generated()).unwrap();
    assert!(rendered.contains("#f1396d"));
    assert!(
        home.config("tarmilian/templates/starship.toml.tpl")
            .is_file()
    );
    assert!(
        home.config("tarmilian/templates/fastfetch.jsonc.tpl")
            .is_file()
    );
    assert_eq!(backup_contents(&home), "old = true\n");

    let manifest: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(home.state("tarmilian/manifest.json")).unwrap())
            .unwrap();
    assert_eq!(manifest["provider"], "omarchy");
    assert_eq!(manifest["apps"][0]["name"], "starship");

    home.cli().args(["apply", "--check"]).assert().success();

    home.cli().args(["uninstall"]).assert().success();
    assert!(
        !fs::symlink_metadata(&target)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(fs::read_to_string(&target).unwrap(), "old = true\n");
    assert!(!home.state("tarmilian/manifest.json").exists());
}

#[test]
fn apply_check_detects_drift() {
    let home = Home::new();
    home.cli()
        .args(["install", "--app", "starship", "--no-hook"])
        .assert()
        .success();

    fs::write(home.generated(), "drifted\n").unwrap();
    home.cli().args(["apply", "--check"]).assert().code(4);

    home.cli().args(["apply"]).assert().success();
    home.cli().args(["apply", "--check"]).assert().success();
}

#[test]
fn apply_dry_run_writes_nothing() {
    let home = Home::new();
    home.cli().args(["apply", "--dry-run"]).assert().success();
    assert!(!home.generated().exists());
    assert!(!home.config("starship.toml").exists());
}

#[test]
fn copy_mode_and_uninstall_restores_regular_files() {
    let home = Home::new();
    fs::write(home.config("starship.toml"), "old = true\n").unwrap();

    home.cli()
        .args(["install", "--app", "starship", "--no-hook", "--copy"])
        .assert()
        .success();

    let target = home.config("starship.toml");
    let meta = fs::symlink_metadata(&target).unwrap();
    assert!(meta.is_file(), "copy mode should leave a regular file");
    assert!(fs::read_to_string(&target).unwrap().contains("#f1396d"));

    home.cli().args(["uninstall"]).assert().success();
    assert_eq!(fs::read_to_string(&target).unwrap(), "old = true\n");
}

#[test]
fn adopt_uses_the_omarchy_template_verbatim() {
    let home = Home::new();
    let themed = home.config("omarchy/themed");
    fs::create_dir_all(&themed).unwrap();
    fs::write(
        themed.join("starship.toml.tpl"),
        "# adopted\nformat = '{{ accent }}'\n",
    )
    .unwrap();

    home.cli()
        .args(["install", "--app", "starship", "--no-hook", "--adopt"])
        .assert()
        .success();

    let adopted = fs::read_to_string(home.config("tarmilian/templates/starship.toml.tpl")).unwrap();
    assert_eq!(adopted, "# adopted\nformat = '{{ accent }}'\n");
    let rendered = fs::read_to_string(home.generated()).unwrap();
    assert_eq!(rendered, "# adopted\nformat = '#f1396d'\n");
}

#[test]
fn omarchy_hook_is_installed_and_removed() {
    let home = Home::new();
    home.cli()
        .args(["install", "--app", "starship"])
        .assert()
        .success();

    let hook = home.config("omarchy/hooks/theme-set.d/50-tarmilian");
    assert!(hook.is_file());
    let contents = fs::read_to_string(&hook).unwrap();
    assert!(contents.contains("Generated by tarmilian"));
    assert!(contents.contains(" apply "));

    home.cli().args(["uninstall"]).assert().success();
    assert!(!hook.exists());
}

#[test]
fn status_json_reports_provider_and_drift() {
    let home = Home::new();
    let output = home.cli().args(["status", "--json"]).output().unwrap();
    assert!(output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["provider"], "omarchy");
    assert_eq!(report["installed"], false);
}
