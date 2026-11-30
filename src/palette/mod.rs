//! Palette model shared by every provider.

pub mod base16;
pub mod detect;
pub mod file;
pub mod gnome;
pub mod json;
pub mod kde;
pub mod omarchy;
pub mod synth;

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

/// A single 24-bit colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Parse `#rrggbb`, `rrggbb`, `#rgb`, `R,G,B`, `rgb(R,G,B)` or `0xRRGGBB`.
    pub fn parse(input: &str) -> Result<Self> {
        let value = input.trim();
        if value.is_empty() {
            bail!("empty colour");
        }

        if let Some(inner) = value
            .strip_prefix("rgb(")
            .or_else(|| value.strip_prefix("RGB("))
            .and_then(|rest| rest.strip_suffix(')'))
        {
            let mut parts = inner.split([',', ' ']).filter(|part| !part.is_empty());
            let r = parts.next().unwrap_or_default().parse::<u8>()?;
            let g = parts.next().unwrap_or_default().parse::<u8>()?;
            let b = parts.next().unwrap_or_default().parse::<u8>()?;
            return Ok(Self::new(r, g, b));
        }

        if value.contains(',') {
            let mut parts = value.split(',').map(str::trim);
            let r = parts.next().unwrap_or_default().parse::<u8>()?;
            let g = parts.next().unwrap_or_default().parse::<u8>()?;
            let b = parts.next().unwrap_or_default().parse::<u8>()?;
            return Ok(Self::new(r, g, b));
        }

        let hex = value
            .strip_prefix('#')
            .or_else(|| value.strip_prefix("0x"))
            .or_else(|| value.strip_prefix("0X"))
            .unwrap_or(value);

        let digits: String = hex.chars().filter(|c| c.is_ascii_hexdigit()).collect();
        let (r, g, b) = match digits.len() {
            3 => {
                let expand = |c: char| u8::from_str_radix(&format!("{c}{c}"), 16);
                (
                    expand(digits.chars().next().unwrap_or('0'))?,
                    expand(digits.chars().nth(1).unwrap_or('0'))?,
                    expand(digits.chars().nth(2).unwrap_or('0'))?,
                )
            }
            6 => (
                u8::from_str_radix(&digits[0..2], 16)?,
                u8::from_str_radix(&digits[2..4], 16)?,
                u8::from_str_radix(&digits[4..6], 16)?,
            ),
            8 => (
                u8::from_str_radix(&digits[0..2], 16)?,
                u8::from_str_radix(&digits[2..4], 16)?,
                u8::from_str_radix(&digits[4..6], 16)?,
            ),
            _ => bail!("invalid colour {input:?}"),
        };

        Ok(Self::new(r, g, b))
    }

    /// `#rrggbb` (lowercase).
    pub fn hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// `rrggbb`.
    pub fn strip(self) -> String {
        format!("{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// `r,g,b` as used by fastfetch escapes.
    pub fn rgb(self) -> String {
        format!("{},{},{}", self.r, self.g, self.b)
    }

    /// Blend `self` toward `other`; `amount` is clamped to 0..=1.
    pub fn mix(self, other: Rgb, amount: f64) -> Rgb {
        let t = amount.clamp(0.0, 1.0);
        let channel = |a: u8, b: u8| -> u8 {
            (a as f64 * (1.0 - t) + b as f64 * t + 0.5)
                .floor()
                .clamp(0.0, 255.0) as u8
        };
        Self::new(
            channel(self.r, other.r),
            channel(self.g, other.g),
            channel(self.b, other.b),
        )
    }

    /// Perceived luminance, 0.0 (black) to 1.0 (white).
    pub fn luminance(self) -> f64 {
        (0.2126 * self.r as f64 + 0.7152 * self.g as f64 + 0.0722 * self.b as f64) / 255.0
    }

    /// WCAG relative luminance.
    pub fn relative_luminance(self) -> f64 {
        let channel = |value: u8| {
            let c = value as f64 / 255.0;
            if c <= 0.039_28 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(self.r) + 0.7152 * channel(self.g) + 0.0722 * channel(self.b)
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.hex())
    }
}

impl FromStr for Rgb {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse(s)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Dark,
    Light,
}

impl Mode {
    pub fn detect(background: Rgb) -> Self {
        if background.luminance() > 0.5 {
            Mode::Light
        } else {
            Mode::Dark
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Dark => "dark",
            Mode::Light => "light",
        }
    }
}

impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Mode {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "dark" => Ok(Mode::Dark),
            "light" => Ok(Mode::Light),
            other => bail!("unknown palette mode {other:?}"),
        }
    }
}

/// The normalised palette every provider produces and every template consumes.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Palette {
    pub name: String,
    pub mode: Mode,
    pub background: Rgb,
    pub foreground: Rgb,
    pub cursor: Rgb,
    pub selection_background: Rgb,
    pub selection_foreground: Rgb,
    pub colors: [Rgb; 16],
    pub accent: Rgb,
    #[serde(default)]
    pub extras: BTreeMap<String, Rgb>,
}

impl Palette {
    /// Build a palette from a background, foreground and accent, deriving the
    /// rest of the ANSI colours with [`synth`].
    pub fn synthesized(
        name: impl Into<String>,
        background: Rgb,
        foreground: Rgb,
        accent: Rgb,
        mode: Mode,
    ) -> Self {
        let colors = synth::ansi_from_base(background, foreground, mode);
        Self {
            name: name.into(),
            mode,
            background,
            foreground,
            cursor: foreground,
            selection_background: colors[8],
            selection_foreground: foreground,
            colors,
            accent,
            extras: BTreeMap::new(),
        }
    }

    /// Resolve `accent` overrides: a palette key (`color4`) or a literal colour.
    pub fn set_accent(&mut self, value: &str) {
        if let Some(color) = self.color_values().get(value) {
            self.accent = *color;
        } else if let Ok(rgb) = Rgb::parse(value) {
            self.accent = rgb;
        }
    }

    /// Every named colour token a template may reference.
    pub fn color_values(&self) -> BTreeMap<String, Rgb> {
        let mut map = BTreeMap::new();

        let names = [
            "black",
            "red",
            "green",
            "yellow",
            "blue",
            "magenta",
            "cyan",
            "white",
            "bright_black",
            "bright_red",
            "bright_green",
            "bright_yellow",
            "bright_blue",
            "bright_magenta",
            "bright_cyan",
            "bright_white",
        ];
        for (index, name) in names.iter().enumerate() {
            map.insert((*name).to_string(), self.colors[index]);
            map.insert(format!("color{index}"), self.colors[index]);
        }

        map.insert("background".into(), self.background);
        map.insert("bg".into(), self.background);
        map.insert("foreground".into(), self.foreground);
        map.insert("fg".into(), self.foreground);
        map.insert("cursor".into(), self.cursor);
        map.insert("accent".into(), self.accent);
        map.insert("selection".into(), self.selection_background);
        map.insert("selection_background".into(), self.selection_background);
        map.insert("selection_foreground".into(), self.selection_foreground);

        map.insert("purple".into(), self.colors[5]);
        map.insert("aqua".into(), self.colors[6]);
        map.insert("orange".into(), self.colors[3]);
        map.insert("brown".into(), self.colors[3].mix(self.background, 0.45));
        map.insert("muted".into(), self.colors[8]);
        map.insert(
            "light_foreground".into(),
            self.foreground.mix(Rgb::new(255, 255, 255), 0.35),
        );
        map.insert(
            "light_fg".into(),
            self.foreground.mix(Rgb::new(255, 255, 255), 0.35),
        );
        map.insert("bright_fg".into(), self.colors[15]);
        map.insert("bright_foreground".into(), self.colors[15]);
        map.insert("dark_foreground".into(), self.colors[8]);
        map.insert("dark_fg".into(), self.colors[8]);
        map.insert(
            "dark_background".into(),
            self.background.mix(Rgb::new(0, 0, 0), 0.35),
        );
        map.insert(
            "dark_bg".into(),
            self.background.mix(Rgb::new(0, 0, 0), 0.35),
        );
        map.insert(
            "darker_background".into(),
            self.background.mix(Rgb::new(0, 0, 0), 0.5),
        );
        map.insert(
            "darker_bg".into(),
            self.background.mix(Rgb::new(0, 0, 0), 0.5),
        );
        map.insert(
            "lighter_background".into(),
            self.background.mix(Rgb::new(255, 255, 255), 0.1),
        );
        map.insert(
            "lighter_bg".into(),
            self.background.mix(Rgb::new(255, 255, 255), 0.1),
        );

        for (key, value) in &self.extras {
            map.insert(key.clone(), *value);
        }

        map
    }

    /// Non-colour template tokens (`mode`, `name`, `provider`).
    pub fn string_values(&self, provider: &str) -> BTreeMap<String, String> {
        BTreeMap::from([
            ("mode".to_string(), self.mode.as_str().to_string()),
            ("name".to_string(), self.name.clone()),
            ("provider".to_string(), provider.to_string()),
        ])
    }
}
