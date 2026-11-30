//! The `{{ … }}` template engine shared with Omarchy's template syntax.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use anyhow::{Result, bail};
use regex::Regex;

use crate::palette::{Palette, Rgb};

static TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{\{\s*([^{}]*?)\s*\}\}").expect("valid token regex"));

#[derive(Clone, Debug, Default)]
pub struct Context {
    pub colors: BTreeMap<String, Rgb>,
    pub values: BTreeMap<String, String>,
}

impl Context {
    pub fn from_palette(palette: &Palette, provider: &str) -> Self {
        Self {
            colors: palette.color_values(),
            values: palette.string_values(provider),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Rendered {
    pub text: String,
    pub warnings: Vec<String>,
}

pub fn render(template: &str, context: &Context, strict: bool) -> Result<Rendered> {
    let mut rendered = Rendered::default();
    let mut last = 0;
    let mut output = String::with_capacity(template.len());

    for capture in TOKEN.captures_iter(template) {
        let whole = capture.get(0).expect("full match");
        let expression = capture
            .get(1)
            .map(|value| value.as_str())
            .unwrap_or_default();

        output.push_str(&template[last..whole.start()]);
        last = whole.end();

        match resolve(expression, context) {
            Ok(Some(value)) => output.push_str(&value),
            Ok(None) => {
                let message = format!("unresolved token {{{{ {expression} }}}}");
                if strict {
                    bail!(message);
                }
                rendered.warnings.push(message);
                output.push_str(whole.as_str());
            }
            Err(error) => {
                if strict {
                    return Err(error);
                }
                rendered
                    .warnings
                    .push(format!("{{{{ {expression} }}}}: {error}"));
                output.push_str(whole.as_str());
            }
        }
    }

    output.push_str(&template[last..]);
    rendered.text = output;
    Ok(rendered)
}

fn resolve(expression: &str, context: &Context) -> Result<Option<String>> {
    let parts: Vec<&str> = expression.split_whitespace().collect();
    if parts.is_empty() {
        return Ok(None);
    }

    if matches!(parts[0], "mix" | "mix_strip" | "mix_rgb") {
        if parts.len() != 4 {
            bail!("mix expects: mix <from> <to> <amount>");
        }
        let from = color(parts[1], context)?;
        let to = color(parts[2], context)?;
        let amount = parse_amount(parts[3])?;
        let mixed = from.mix(to, amount);
        return Ok(Some(match parts[0] {
            "mix_strip" => mixed.strip(),
            "mix_rgb" => mixed.rgb(),
            _ => mixed.hex(),
        }));
    }

    if parts.len() != 1 {
        return Ok(None);
    }

    let token = parts[0];
    if let Ok(value) = color(token, context) {
        return Ok(Some(value.hex()));
    }

    if let Some(base) = token.strip_suffix("_strip") {
        if let Ok(value) = color(base, context) {
            return Ok(Some(value.strip()));
        }
    }

    if let Some(base) = token.strip_suffix("_rgb") {
        if let Ok(value) = color(base, context) {
            return Ok(Some(value.rgb()));
        }
    }

    if let Some(value) = context.values.get(token) {
        return Ok(Some(value.clone()));
    }

    Ok(None)
}

fn color(token: &str, context: &Context) -> Result<Rgb> {
    if let Some(value) = context.colors.get(token) {
        return Ok(*value);
    }
    if let Some(value) = context.values.get(token) {
        if let Ok(rgb) = Rgb::parse(value) {
            return Ok(rgb);
        }
    }
    bail!("unknown colour {token:?}")
}

fn parse_amount(value: &str) -> Result<f64> {
    let (number, percent) = match value.strip_suffix('%') {
        Some(number) => (number, true),
        None => (value, false),
    };
    let amount: f64 = number
        .parse()
        .map_err(|_| anyhow::anyhow!("invalid mix amount {value:?}"))?;
    if !amount.is_finite() || amount < 0.0 {
        bail!("invalid mix amount {value:?}");
    }
    // `20` and `20%` mean 20 percent; `0.2` means 20 percent; `150%` clamps.
    let fraction = if percent || amount > 1.0 {
        amount / 100.0
    } else {
        amount
    };
    Ok(fraction.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> Context {
        let mut colors = BTreeMap::new();
        colors.insert("accent".to_string(), Rgb::new(0xf1, 0x39, 0x6d));
        colors.insert("background".to_string(), Rgb::new(0x19, 0x14, 0x14));
        colors.insert("foreground".to_string(), Rgb::new(0xff, 0xea, 0xf2));
        Context {
            colors,
            values: BTreeMap::from([("mode".to_string(), "dark".to_string())]),
        }
    }

    #[test]
    fn substitutes_colors_and_modifiers() {
        let rendered = render(
            "{{ accent }} {{ accent_strip }} {{ accent_rgb }} {{ mode }}",
            &context(),
            true,
        )
        .unwrap();
        assert_eq!(rendered.text, "#f1396d f1396d 241,57,109 dark");
    }

    #[test]
    fn mixes_with_percentages_like_omarchy() {
        let rendered = render("{{ mix accent background 20% }}", &context(), true).unwrap();
        assert_eq!(rendered.text, "#c6325b");
    }

    #[test]
    fn strict_mode_rejects_unknown_tokens() {
        assert!(render("{{ nope }}", &context(), true).is_err());
        let lenient = render("{{ nope }}", &context(), false).unwrap();
        assert_eq!(lenient.text, "{{ nope }}");
        assert_eq!(lenient.warnings.len(), 1);
    }
}
