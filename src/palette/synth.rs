//! Derive a coherent 16-colour ANSI palette when the desktop only provides a
//! background, foreground and accent (GNOME and KDE).

use super::{Mode, Rgb};

/// Convert HSL (hue in degrees, saturation and lightness in 0..=1) to RGB.
pub fn hsl_to_rgb(hue: f64, saturation: f64, lightness: f64) -> Rgb {
    let h = hue.rem_euclid(360.0) / 360.0;
    let s = saturation.clamp(0.0, 1.0);
    let l = lightness.clamp(0.0, 1.0);

    if s == 0.0 {
        let value = (l * 255.0).round() as u8;
        return Rgb::new(value, value, value);
    }

    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;

    let channel = |mut t: f64| -> u8 {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        let value = if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        };
        (value * 255.0).round().clamp(0.0, 255.0) as u8
    };

    Rgb::new(channel(h + 1.0 / 3.0), channel(h), channel(h - 1.0 / 3.0))
}

const HUES: [f64; 6] = [2.0, 122.0, 50.0, 220.0, 300.0, 185.0];

/// Build the sixteen ANSI colours around a base pair.
pub fn ansi_from_base(background: Rgb, foreground: Rgb, mode: Mode) -> [Rgb; 16] {
    let (saturation, normal_lightness, bright_lightness) = match mode {
        Mode::Dark => (0.58, 0.62, 0.74),
        Mode::Light => (0.62, 0.40, 0.30),
    };

    let mut colors = [background; 16];
    colors[0] = background;
    colors[7] = foreground;
    colors[8] = background.mix(foreground, 0.18);
    colors[15] = foreground;

    for (index, hue) in HUES.iter().enumerate() {
        colors[index + 1] = hsl_to_rgb(*hue, saturation, normal_lightness);
        colors[index + 9] = hsl_to_rgb(*hue, saturation, bright_lightness);
    }

    // Keep black/white slots coherent with the base pair.
    colors[8] = background.mix(foreground, 0.18);
    colors[15] = foreground.mix(Rgb::new(255, 255, 255), 0.12);

    colors
}
