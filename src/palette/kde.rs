//! KDE Plasma: `kdeglobals`, with ANSI colours from the active Konsole scheme
//! when one is available.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use ini::Ini;

use super::{Mode, Palette, Rgb, synth};
use crate::paths::Paths;

fn value(ini: &Ini, section: &str, key: &str) -> Option<String> {
    ini.get_from(Some(section), key)
        .map(str::trim)
        .map(str::to_string)
}

fn color(ini: &Ini, section: &str, key: &str) -> Option<Rgb> {
    value(ini, section, key).and_then(|value| Rgb::parse(&value).ok())
}

pub fn load(paths: &Paths) -> Result<Palette> {
    let path = paths.kdeglobals();
    let ini = Ini::load_from_file(&path)
        .with_context(|| format!("failed to read KDE palette {}", path.display()))?;

    let background = color(&ini, "Colors:Window", "BackgroundNormal")
        .or_else(|| color(&ini, "Colors:View", "BackgroundNormal"))
        .unwrap_or(Rgb::new(0x1e, 0x1e, 0x1e));
    let foreground = color(&ini, "Colors:Window", "ForegroundNormal")
        .or_else(|| color(&ini, "Colors:View", "ForegroundNormal"))
        .unwrap_or(Rgb::new(0xf0, 0xf0, 0xf0));
    let selection_background = color(&ini, "Colors:Selection", "BackgroundNormal")
        .unwrap_or_else(|| background.mix(foreground, 0.2));
    let selection_foreground =
        color(&ini, "Colors:Selection", "ForegroundNormal").unwrap_or(foreground);

    let scheme_name = value(&ini, "General", "ColorScheme")
        .or_else(|| value(&ini, "Appearance", "ColorScheme"))
        .or_else(|| value(&ini, "General", "Name"));

    let mode = Mode::detect(background);
    let mut colors = synth::ansi_from_base(background, foreground, mode);

    if let Some(konsole) = konsole_colors(paths) {
        for (index, color) in konsole.colors.iter().enumerate() {
            if let Some(color) = color {
                colors[index] = *color;
            }
        }
        colors[0] = konsole.background.unwrap_or(background);
        colors[7] = konsole.foreground.unwrap_or(foreground);
    }

    colors[0] = background;
    colors[7] = foreground;

    let name = scheme_name
        .map(|scheme| format!("KDE ({scheme})"))
        .unwrap_or_else(|| "KDE".to_string());

    Ok(Palette {
        name,
        mode,
        background,
        foreground,
        cursor: foreground,
        selection_background,
        selection_foreground,
        colors,
        accent: selection_background,
        extras: Default::default(),
    })
}

struct KonsoleColors {
    background: Option<Rgb>,
    foreground: Option<Rgb>,
    colors: [Option<Rgb>; 16],
}

fn konsole_colors(paths: &Paths) -> Option<KonsoleColors> {
    let scheme_path = konsole_scheme_path(paths)?;
    let ini = Ini::load_from_file(&scheme_path).ok()?;

    let background = color(&ini, "Background", "Color");
    let foreground = color(&ini, "Foreground", "Color");
    let mut colors = [None; 16];
    let mut found = 0;
    for (index, slot) in colors.iter_mut().enumerate() {
        if let Some(color) = color(&ini, &format!("Color{index}"), "Color") {
            *slot = Some(color);
            found += 1;
        }
    }

    if found < 8 && background.is_none() && foreground.is_none() {
        return None;
    }

    Some(KonsoleColors {
        background,
        foreground,
        colors,
    })
}

fn konsole_scheme_path(paths: &Paths) -> Option<PathBuf> {
    let profile_name = Ini::load_from_file(paths.konsolerc())
        .ok()
        .and_then(|ini| value(&ini, "Desktop Entry", "DefaultProfile"))
        .filter(|name| !name.is_empty());

    let profile_path = profile_name
        .as_deref()
        .map(|name| paths.konsole_user_dir().join(name))
        .filter(|path| path.is_file());

    let scheme_name = profile_path
        .and_then(|path| Ini::load_from_file(path).ok())
        .and_then(|ini| {
            value(&ini, "Appearance", "ColorScheme")
                .or_else(|| value(&ini, "General", "ColorScheme"))
        })
        .filter(|name| !name.is_empty())
        .or_else(|| {
            // No profile: use the only user-installed scheme, if unambiguous.
            let mut schemes = fs::read_dir(paths.konsole_user_dir())
                .ok()?
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| {
                    path.extension()
                        .and_then(|extension| extension.to_str())
                        .map(|extension| extension.eq_ignore_ascii_case("colorscheme"))
                        .unwrap_or(false)
                })
                .collect::<Vec<_>>();
            schemes.sort();
            if schemes.len() == 1 {
                let stem = schemes[0].file_stem()?.to_str()?.to_string();
                return Some(stem);
            }
            None
        })?;

    let filename = format!("{scheme_name}.colorscheme");
    let mut candidates = vec![paths.konsole_user_dir().join(&filename)];
    for root in ["/usr/share/konsole", "/usr/local/share/konsole"] {
        candidates.push(Path::new(root).join(&filename));
    }
    candidates.into_iter().find(|path| path.is_file())
}
