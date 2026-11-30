//! Every provider normalises into the same [`Palette`].

use std::fs;
use std::path::{Path, PathBuf};

use tarmilian::palette::{Mode, base16, file, gnome, json, kde, omarchy};
use tarmilian::paths::Paths;
use tarmilian::runner::MockRunner;
use tempfile::TempDir;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

#[test]
fn omarchy_red_monarch() {
    let palette = omarchy::load(&fixture("omarchy-red-monarch.toml")).unwrap();
    assert_eq!(palette.mode, Mode::Dark);
    assert_eq!(palette.background.hex(), "#191414");
    assert_eq!(palette.foreground.hex(), "#ffeaf2");
    assert_eq!(palette.accent.hex(), "#f1396d");
    assert_eq!(palette.colors[1].hex(), "#f1396d");
    assert_eq!(palette.colors[8].hex(), "#2a2025");
}

#[test]
fn omarchy_named_colours_are_mapped_to_ansi_slots() {
    // Catppuccin Latte defines friendly names instead of color0..15.
    let palette = omarchy::load(&fixture("omarchy-catppuccin-latte.toml")).unwrap();
    assert_eq!(palette.mode, Mode::Light);
    assert_eq!(palette.background.hex(), "#eff1f5");
    assert_eq!(palette.foreground.hex(), "#4c4f69");
    assert_eq!(palette.accent.hex(), "#1e66f5");
    assert_eq!(palette.colors[1].hex(), "#d20f39");
    assert_eq!(palette.colors[4].hex(), "#1e66f5");
    assert_eq!(palette.colors[8].hex(), "#acb0be");
    assert_eq!(
        palette.extras.get("orange").map(|color| color.hex()),
        Some("#d84e2b".to_string())
    );
}

#[test]
fn pywal_json() {
    let palette = json::load(&fixture("pywal.json"), "pywal").unwrap();
    assert_eq!(palette.background.hex(), "#101014");
    assert_eq!(palette.foreground.hex(), "#c0caf5");
    assert_eq!(palette.colors[4].hex(), "#7aa2f7");
    assert_eq!(palette.accent.hex(), "#7aa2f7");
    assert!(palette.name.contains("night-sky"));
}

#[test]
fn wallust_json() {
    let palette = json::load(&fixture("wallust.json"), "wallust").unwrap();
    assert_eq!(palette.background.hex(), "#1b1b1b");
    assert_eq!(palette.colors[1].hex(), "#cc6666");
    assert_eq!(palette.accent.hex(), "#7c9fd0");
}

#[test]
fn base16_yaml() {
    let palette = base16::load(&fixture("gruvbox-dark.yaml")).unwrap();
    assert_eq!(palette.mode, Mode::Dark);
    assert_eq!(palette.background.hex(), "#1d2021");
    assert_eq!(palette.foreground.hex(), "#d5c4a1");
    assert_eq!(palette.accent.hex(), "#83a598");
    assert_eq!(palette.colors[1].hex(), "#fb4934");
    assert_eq!(palette.selection_background.hex(), "#504945");
    assert_eq!(
        palette.extras.get("base0A").map(|color| color.hex()),
        Some("#fabd2f".to_string())
    );
}

#[test]
fn base16_json_is_also_accepted() {
    let temp = TempDir::new().unwrap();
    let path = temp.path().join("scheme.json");
    let mut object = serde_json::Map::new();
    for (index, value) in [
        "#000000", "#111111", "#222222", "#333333", "#444444", "#eeeeee", "#ffffff", "#fefefe",
        "#ff0000", "#00ff00", "#0000ff", "#ffff00", "#00ffff", "#ff00ff", "#123456", "#654321",
    ]
    .iter()
    .enumerate()
    {
        object.insert(format!("base0{index:X}"), serde_json::Value::from(*value));
    }
    fs::write(&path, serde_json::to_string(&object).unwrap()).unwrap();
    let palette = base16::load(&path).unwrap();
    assert_eq!(palette.accent.hex(), "#ff00ff");
}

#[test]
fn generic_file_provider_sniffs_the_shape() {
    let toml = file::load(&fixture("omarchy-red-monarch.toml")).unwrap();
    assert_eq!(toml.accent.hex(), "#f1396d");

    let pywal = file::load(&fixture("pywal.json")).unwrap();
    assert_eq!(pywal.background.hex(), "#101014");

    let scheme = file::load(&fixture("gruvbox-dark.yaml")).unwrap();
    assert_eq!(scheme.background.hex(), "#1d2021");
}

#[test]
fn kde_kdeglobals() {
    let temp = TempDir::new().unwrap();
    let paths = Paths::with_root(temp.path());
    fs::create_dir_all(paths.config.clone()).unwrap();
    fs::copy(fixture("kdeglobals"), paths.kdeglobals()).unwrap();

    let palette = kde::load(&paths).unwrap();
    assert_eq!(palette.background.hex(), "#232629");
    assert_eq!(palette.foreground.hex(), "#eff0f1");
    assert_eq!(palette.selection_background.hex(), "#3daee9");
    assert_eq!(palette.accent.hex(), "#3daee9");
    assert_eq!(palette.mode, Mode::Dark);
    assert!(palette.name.contains("BreezeDark"));
}

#[test]
fn gnome_gsettings_with_mock_runner() {
    let temp = TempDir::new().unwrap();
    let paths = Paths::with_root(temp.path());

    let runner = MockRunner::new()
        .with(
            "gsettings",
            &["get", "org.gnome.desktop.interface", "accent-color"],
            "'teal'\n",
        )
        .with(
            "gsettings",
            &["get", "org.gnome.desktop.interface", "color-scheme"],
            "'prefer-dark'\n",
        )
        .with(
            "gsettings",
            &["get", "org.gnome.desktop.interface", "gtk-theme"],
            "'Adwaita-dark'\n",
        );

    let palette = gnome::load(&paths, &runner).unwrap();
    assert_eq!(palette.mode, Mode::Dark);
    assert_eq!(palette.accent.hex(), "#2190a4");
    assert_eq!(palette.background.hex(), "#242424");
    assert_eq!(palette.foreground.hex(), "#ffffff");
    assert!(palette.name.contains("teal"));
}
