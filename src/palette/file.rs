//! Explicit palette files: TOML, JSON (pywal shape or flat) and YAML (base16).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};

use super::{Palette, base16, json, omarchy};

pub fn load(path: &Path) -> Result<Palette> {
    let text = fs::read_to_string(path)
        .with_context(|| format!("failed to read palette {}", path.display()))?;
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    match extension.as_str() {
        "yaml" | "yml" => {
            let map: BTreeMap<String, String> = serde_yaml_ng::from_str(&text)
                .with_context(|| format!("failed to parse {}", path.display()))?;
            if has_base16(&map.keys().cloned().collect::<Vec<_>>()) {
                base16::from_map(&map)
            } else {
                omarchy::from_table(&table_from_map(&map))
            }
        }
        "json" => {
            let value: serde_json::Value = serde_json::from_str(&text)
                .with_context(|| format!("failed to parse {}", path.display()))?;
            let keys = value
                .as_object()
                .map(|object| object.keys().cloned().collect::<Vec<_>>())
                .unwrap_or_default();
            if has_base16(&keys) {
                let map = string_map(value);
                base16::from_map(&map)
            } else if value.get("special").is_some() || value.get("colors").is_some() {
                json::from_value(&value, "file", path)
            } else if value.get("palette").is_some() {
                let map = string_map(
                    value
                        .get("palette")
                        .cloned()
                        .unwrap_or(serde_json::Value::Null),
                );
                omarchy::from_table(&table_from_map(&map))
            } else {
                json::from_value(&value, "file", path)
            }
        }
        "toml" | "tml" => {
            let mut table: toml::Table = toml::from_str(&text)
                .with_context(|| format!("failed to parse {}", path.display()))?;
            if has_base16(&table.keys().cloned().collect::<Vec<_>>()) {
                let map = table
                    .iter()
                    .filter_map(|(key, value)| {
                        value.as_str().map(|value| (key.clone(), value.to_string()))
                    })
                    .collect::<BTreeMap<_, _>>();
                return base16::from_map(&map);
            }
            if let Some(toml::Value::Table(palette)) = table.get("palette").cloned() {
                let mut merged = palette.clone();
                table.remove("palette");
                for (key, value) in table {
                    merged.insert(key, value);
                }
                table = merged;
            }
            omarchy::from_table(&table)
        }
        other => bail!(
            "unsupported palette extension {other:?} for {}",
            path.display()
        ),
    }
}

fn has_base16(keys: &[String]) -> bool {
    let mut count = 0;
    for key in keys {
        if key.len() == 6 && key.to_ascii_lowercase().starts_with("base0") {
            count += 1;
        }
    }
    count >= 8
}

fn string_map(value: serde_json::Value) -> BTreeMap<String, String> {
    value
        .as_object()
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

fn table_from_map(map: &BTreeMap<String, String>) -> toml::Table {
    map.iter()
        .map(|(key, value)| (key.clone(), toml::Value::String(value.clone())))
        .collect()
}
