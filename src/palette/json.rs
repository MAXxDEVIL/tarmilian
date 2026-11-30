//! pywal / wallust `colors.json` palettes (same on-disk schema).

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde_json::Value;

use super::{Mode, Palette, Rgb, synth};

fn as_color(value: Option<&Value>) -> Option<Rgb> {
    value
        .and_then(Value::as_str)
        .and_then(|value| Rgb::parse(value).ok())
}

pub fn load(path: &Path, provider: &str) -> Result<Palette> {
    let text = fs::read_to_string(path)
        .with_context(|| format!("failed to read palette {}", path.display()))?;
    let value: Value = serde_json::from_str(&text)
        .with_context(|| format!("failed to parse {}", path.display()))?;
    from_value(&value, provider, path)
}

pub fn from_value(value: &Value, provider: &str, _path: &Path) -> Result<Palette> {
    let colors_value = value.get("colors");
    let special = value.get("special");

    let lookup = |key: &str| -> Option<Rgb> {
        as_color(colors_value.and_then(|colors| colors.get(key)))
            .or_else(|| as_color(value.get(key)))
    };

    let background = lookup("background")
        .or_else(|| as_color(special.and_then(|special| special.get("background"))))
        .or_else(|| lookup("color0"))
        .unwrap_or(Rgb::new(0x1e, 0x1e, 0x2e));
    let foreground = lookup("foreground")
        .or_else(|| as_color(special.and_then(|special| special.get("foreground"))))
        .or_else(|| lookup("color7"))
        .unwrap_or(Rgb::new(0xcd, 0xd6, 0xf4));
    let cursor = lookup("cursor")
        .or_else(|| as_color(special.and_then(|special| special.get("cursor"))))
        .unwrap_or(foreground);

    let mode = value
        .get("mode")
        .and_then(Value::as_str)
        .and_then(|mode| mode.parse::<Mode>().ok())
        .unwrap_or_else(|| Mode::detect(background));

    let mut colors = synth::ansi_from_base(background, foreground, mode);
    for (index, slot) in colors.iter_mut().enumerate() {
        if let Some(color) = lookup(&format!("color{index}")) {
            *slot = color;
        }
    }
    colors[0] = background;
    colors[7] = foreground;

    let accent = as_color(value.get("accent"))
        .or_else(|| as_color(colors_value.and_then(|colors| colors.get("accent"))))
        .unwrap_or(colors[4]);
    let selection_background = lookup("selection_background")
        .or_else(|| lookup("selection"))
        .unwrap_or_else(|| background.mix(foreground, 0.18));
    let selection_foreground = lookup("selection_foreground").unwrap_or(foreground);

    let name = value
        .get("wallpaper")
        .and_then(Value::as_str)
        .and_then(|wallpaper| Path::new(wallpaper).file_stem())
        .and_then(|stem| stem.to_str())
        .map(|stem| format!("{provider} ({stem})"))
        .unwrap_or_else(|| provider.to_string());

    Ok(Palette {
        name,
        mode,
        background,
        foreground,
        cursor,
        selection_background,
        selection_foreground,
        colors,
        accent,
        extras: Default::default(),
    })
}
