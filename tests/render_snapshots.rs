//! Golden renders: the built-in templates against every provider fixture.

use std::fs;
use std::path::{Path, PathBuf};

use tarmilian::palette::file;
use tarmilian::template::{Context, render};

const STARSHIP: &str = include_str!("../src/assets/starship.toml.tpl");
const FASTFETCH: &str = include_str!("../src/assets/fastfetch.jsonc.tpl");

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn snapshot(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/snapshots")
        .join(name)
}

fn render_for(fixture_name: &str, template: &str) -> String {
    let palette = file::load(&fixture(fixture_name)).unwrap();
    let context = Context::from_palette(&palette, "file");
    let output = render(template, &context, true).unwrap();
    assert!(output.warnings.is_empty(), "{:?}", output.warnings);
    output.text
}

fn assert_snapshot(name: &str, actual: &str) {
    let path = snapshot(name);
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, actual).unwrap();
        return;
    }
    let expected = fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!(
            "missing snapshot {} (run UPDATE_SNAPSHOTS=1 cargo test)",
            path.display()
        )
    });
    assert_eq!(actual, expected, "snapshot mismatch for {}", path.display());
}

#[test]
fn starship_red_monarch() {
    let output = render_for("omarchy-red-monarch.toml", STARSHIP);
    assert!(output.contains("#f1396d"));
    assert!(output.contains("#c6325b"));
    assert!(!output.contains("{{"), "unresolved token in output");
    // Starship must accept the rendered file.
    toml::from_str::<toml::Value>(&output).expect("rendered starship config is not valid TOML");
    assert_snapshot("starship-red-monarch.toml", &output);
}

#[test]
fn fastfetch_red_monarch() {
    let output = render_for("omarchy-red-monarch.toml", FASTFETCH);
    assert!(output.contains("\\u001b[38;2;241,57,109m"));
    assert!(output.contains("\"keyColor\": \"#f1396d\""));
    assert!(!output.contains("{{"), "unresolved token in output");
    assert_snapshot("fastfetch-red-monarch.jsonc", &output);
}

#[test]
fn starship_catppuccin_latte() {
    let output = render_for("omarchy-catppuccin-latte.toml", STARSHIP);
    assert!(output.contains("#1e66f5"));
    assert!(!output.contains("#f1396d"));
    toml::from_str::<toml::Value>(&output).expect("rendered starship config is not valid TOML");
    assert_snapshot("starship-catppuccin-latte.toml", &output);
}

#[test]
fn starship_base16_gruvbox() {
    let output = render_for("gruvbox-dark.yaml", STARSHIP);
    assert!(output.contains("#83a598"));
    toml::from_str::<toml::Value>(&output).expect("rendered starship config is not valid TOML");
    assert_snapshot("starship-gruvbox-dark.toml", &output);
}

#[test]
fn unknown_tokens_fail_in_strict_mode() {
    let context = Context::default();
    assert!(render("{{ nope }}", &context, true).is_err());
}
