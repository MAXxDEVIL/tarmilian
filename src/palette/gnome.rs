//! GNOME: `gsettings` plus the active GTK theme's CSS `@define-color` values.

use std::fs;
use std::path::PathBuf;

use anyhow::Result;
use regex::Regex;

use super::{Mode, Palette, Rgb};
use crate::paths::Paths;
use crate::runner::CommandRunner;

fn gsettings(runner: &dyn CommandRunner, key: &str) -> Option<String> {
    let output = runner
        .output("gsettings", &["get", "org.gnome.desktop.interface", key])
        .ok()?;
    Some(
        output
            .trim()
            .trim_matches('\'')
            .trim_matches('"')
            .to_string(),
    )
}

fn accent_color(name: &str) -> Option<Rgb> {
    let hex = match name.to_ascii_lowercase().as_str() {
        "blue" => "#3584e4",
        "teal" => "#2190a4",
        "green" => "#3a944a",
        "yellow" => "#c88800",
        "orange" => "#ed5b00",
        "red" => "#e62d42",
        "pink" => "#d56199",
        "purple" => "#9141ac",
        "slate" => "#6f8396",
        _ => return None,
    };
    Rgb::parse(hex).ok()
}

pub fn load(paths: &Paths, runner: &dyn CommandRunner) -> Result<Palette> {
    let accent_name = gsettings(runner, "accent-color").unwrap_or_else(|| "blue".into());
    let color_scheme = gsettings(runner, "color-scheme").unwrap_or_else(|| "default".into());
    let gtk_theme = gsettings(runner, "gtk-theme");

    let dark = color_scheme.contains("dark")
        || gtk_theme
            .as_deref()
            .map(|theme| theme.to_ascii_lowercase().contains("dark"))
            .unwrap_or(false);

    let (fallback_background, fallback_foreground) = if dark {
        (Rgb::new(0x24, 0x24, 0x24), Rgb::new(0xff, 0xff, 0xff))
    } else {
        (Rgb::new(0xfa, 0xfa, 0xfa), Rgb::new(0x1e, 0x1e, 0x1e))
    };

    let css = gtk_theme
        .as_deref()
        .and_then(|theme| find_gtk_css(paths, theme))
        .and_then(|path| fs::read_to_string(path).ok());

    let defined = |name: &str| -> Option<Rgb> {
        let css = css.as_deref()?;
        let pattern = format!(
            r"@define-color\s+{name}\s+(#[0-9a-fA-F]{{6}}|[0-9]+\s*,\s*[0-9]+\s*,\s*[0-9]+)\s*;"
        );
        let regex = Regex::new(&pattern).ok()?;
        let capture = regex.captures(css)?;
        Rgb::parse(capture.get(1)?.as_str()).ok()
    };

    let background = defined("theme_bg_color").unwrap_or(fallback_background);
    let foreground = defined("theme_fg_color").unwrap_or(fallback_foreground);
    let accent = accent_color(&accent_name)
        .or_else(|| defined("theme_selected_bg_color"))
        .unwrap_or(Rgb::new(0x35, 0x84, 0xe4));
    let selection_background = defined("theme_selected_bg_color").unwrap_or(accent);
    let selection_foreground = defined("theme_selected_fg_color").unwrap_or(foreground);

    let mode = if dark {
        Mode::Dark
    } else {
        Mode::detect(background)
    };
    let mut palette = Palette::synthesized(
        format!("GNOME ({accent_name})"),
        background,
        foreground,
        accent,
        mode,
    );
    palette.selection_background = selection_background;
    palette.selection_foreground = selection_foreground;
    palette.cursor = foreground;

    Ok(palette)
}

fn find_gtk_css(paths: &Paths, theme: &str) -> Option<PathBuf> {
    let mut roots = vec![
        paths.data.join("themes"),
        paths.home.join(".themes"),
        PathBuf::from("/usr/share/themes"),
    ];
    roots.dedup();
    for root in roots {
        for version in ["gtk-3.0", "gtk-4.0"] {
            let candidate = root.join(theme).join(version).join("gtk.css");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}
