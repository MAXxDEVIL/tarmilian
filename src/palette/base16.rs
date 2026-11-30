//! base16 / base24 schemes (flavours, base16-manager, hand-written YAML or JSON).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use super::{Mode, Palette, Rgb};
use crate::runner::CommandRunner;

const BASE_KEYS: [&str; 16] = [
    "base00", "base01", "base02", "base03", "base04", "base05", "base06", "base07", "base08",
    "base09", "base0A", "base0B", "base0C", "base0D", "base0E", "base0F",
];

pub fn load(path: &Path) -> Result<Palette> {
    let text = fs::read_to_string(path)
        .with_context(|| format!("failed to read base16 scheme {}", path.display()))?;

    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    let map = if extension == "json" {
        let value: serde_json::Value = serde_json::from_str(&text)
            .with_context(|| format!("failed to parse {}", path.display()))?;
        json_to_map(&value)
    } else {
        let value: serde_json::Value = serde_yaml_ng::from_str(&text)
            .with_context(|| format!("failed to parse {}", path.display()))?;
        json_to_map(&value)
    };

    from_map(&map)
}

fn json_to_map(value: &serde_json::Value) -> BTreeMap<String, String> {
    let object = value
        .get("palette")
        .and_then(serde_json::Value::as_object)
        .or_else(|| value.as_object());

    object
        .map(|object| {
            object
                .iter()
                .filter_map(|(key, value)| {
                    value.as_str().map(|value| (key.clone(), value.to_string()))
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn from_map(map: &BTreeMap<String, String>) -> Result<Palette> {
    let lookup = |key: &str| -> Option<Rgb> {
        map.iter()
            .find(|(candidate, _)| candidate.eq_ignore_ascii_case(key))
            .and_then(|(_, value)| Rgb::parse(value).ok())
    };

    let base: Vec<Rgb> = BASE_KEYS
        .iter()
        .map(|key| lookup(key).ok_or_else(|| anyhow::anyhow!("base16 scheme is missing {key}")))
        .collect::<Result<Vec<_>>>()?;

    if base.len() != 16 {
        bail!("base16 scheme must define base00..base0F");
    }

    let mapping: [usize; 16] = [0, 8, 11, 10, 13, 14, 12, 5, 3, 8, 11, 10, 13, 14, 12, 7];
    let mut colors = [base[0]; 16];
    for (index, base_index) in mapping.iter().enumerate() {
        colors[index] = base[*base_index];
    }
    colors[0] = base[0];
    colors[7] = base[5];
    colors[15] = base[7];

    let background = base[0];
    let foreground = base[5];
    let accent = base[13];
    let mode = Mode::detect(background);

    let mut extras = BTreeMap::new();
    for (index, key) in BASE_KEYS.iter().enumerate() {
        extras.insert((*key).to_string(), base[index]);
        extras.insert(key.to_ascii_lowercase(), base[index]);
    }

    let name = map
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("scheme") || key.eq_ignore_ascii_case("name"))
        .map(|(_, value)| value.clone())
        .unwrap_or_else(|| "base16".to_string());

    Ok(Palette {
        name,
        mode,
        background,
        foreground,
        cursor: base[5],
        selection_background: base[2],
        selection_foreground: base[5],
        colors,
        accent,
        extras,
    })
}

/// Locate the scheme selected by `flavours current`, when flavours is installed.
pub fn find_current(paths: &crate::paths::Paths, runner: &dyn CommandRunner) -> Option<PathBuf> {
    let name = runner
        .output("flavours", &["current"])
        .ok()?
        .trim()
        .to_string();
    if name.is_empty() {
        return None;
    }

    let mut roots = vec![
        paths.data.join("flavours"),
        paths.config.join("flavours"),
        paths.home.join(".local/share/flavours"),
    ];
    roots.dedup();

    for root in roots {
        if let Some(found) = find_named(&root, &name, 0) {
            return Some(found);
        }
    }
    None
}

fn find_named(dir: &Path, stem: &str, depth: usize) -> Option<PathBuf> {
    if depth > 6 || !dir.is_dir() {
        return None;
    }
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_named(&path, stem, depth + 1) {
                return Some(found);
            }
            continue;
        }
        let file_stem = path.file_stem().and_then(|value| value.to_str());
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| value.to_ascii_lowercase());
        if file_stem == Some(stem) && matches!(extension.as_deref(), Some("yaml" | "yml" | "json"))
        {
            return Some(path);
        }
    }
    None
}
