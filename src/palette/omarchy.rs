//! Omarchy themes: a flat `colors.toml`.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use super::{Mode, Palette, Rgb, synth};

pub fn load(path: &Path) -> Result<Palette> {
    let text = fs::read_to_string(path)
        .with_context(|| format!("failed to read Omarchy palette {}", path.display()))?;
    let table: toml::Table =
        toml::from_str(&text).with_context(|| format!("failed to parse {}", path.display()))?;
    from_table(&table)
}

pub fn from_table(table: &toml::Table) -> Result<Palette> {
    let get = |key: &str| -> Option<Rgb> {
        table
            .get(key)
            .and_then(|value| value.as_str())
            .and_then(|value| Rgb::parse(value).ok())
    };

    let background = get("background")
        .or_else(|| get("color0"))
        .unwrap_or(Rgb::new(0x19, 0x19, 0x19));
    let foreground = get("foreground")
        .or_else(|| get("color7"))
        .unwrap_or(Rgb::new(0xee, 0xee, 0xee));
    let mode = table
        .get("mode")
        .or_else(|| table.get("theme_type"))
        .and_then(|value| value.as_str())
        .and_then(|value| value.parse::<Mode>().ok())
        .unwrap_or_else(|| Mode::detect(background));

    let mut colors = synth::ansi_from_base(background, foreground, mode);

    // Named ANSI aliases: Omarchy themes may define either `color0..15` or
    // friendly names such as `red`, `bright_blue` or `muted`.
    let aliases: [(&str, usize); 18] = [
        ("black", 0),
        ("red", 1),
        ("green", 2),
        ("yellow", 3),
        ("blue", 4),
        ("magenta", 5),
        ("cyan", 6),
        ("white", 7),
        ("bright_black", 8),
        ("bright_red", 9),
        ("bright_green", 10),
        ("bright_yellow", 11),
        ("bright_blue", 12),
        ("bright_magenta", 13),
        ("bright_cyan", 14),
        ("bright_white", 15),
        ("muted", 8),
        ("light_foreground", 15),
    ];
    for (name, index) in aliases {
        if let Some(color) = get(name) {
            colors[index] = color;
        }
    }

    // Explicit `colorN` keys win over named aliases.
    for (index, slot) in colors.iter_mut().enumerate() {
        if let Some(color) = get(&format!("color{index}")) {
            *slot = color;
        }
    }
    colors[0] = background;
    colors[7] = foreground;

    let accent = get("accent").or_else(|| get("color4")).unwrap_or(colors[4]);
    let selection_background = get("selection_background")
        .or_else(|| get("selection"))
        .unwrap_or_else(|| background.mix(foreground, 0.18));
    let selection_foreground = get("selection_foreground").unwrap_or(foreground);
    let cursor = get("cursor").unwrap_or(foreground);

    let mut palette = Palette {
        name: "Omarchy".into(),
        mode,
        background,
        foreground,
        cursor,
        selection_background,
        selection_foreground,
        colors,
        accent,
        extras: Default::default(),
    };

    // Every colour defined by the theme stays addressable in templates
    // (`{{ orange }}`, `{{ base0D }}`, …), not just the ANSI slots.
    for (key, value) in table {
        if let Some(value) = value.as_str().and_then(|value| Rgb::parse(value).ok()) {
            palette.extras.insert(key.clone(), value);
            palette.extras.insert(key.to_ascii_lowercase(), value);
        }
    }

    Ok(palette)
}
