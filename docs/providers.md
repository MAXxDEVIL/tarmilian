# Providers

A provider turns a desktop palette into the normalised model every template
consumes:

```rust
Palette {
    name, mode,
    background, foreground, cursor,
    selection_background, selection_foreground,
    colors: [Rgb; 16],
    accent,
    extras: { key: Rgb },
}
```

`extras` keeps every other colour the source defines, so templates can use
`{{ orange }}`, `{{ base0D }}`, `{{ muted }}` and similar keys.

## Detection

Order: `omarchy → kde → gnome → wallust → pywal → base16`.

- KDE is only considered inside a KDE session and when `~/.config/kdeglobals`
  exists.
- GNOME is only considered inside a GNOME session.
- base16 requires `flavours current` to resolve to a scheme file.
- `file` is never auto-selected.

Override with `--provider <name>` or `--colors <path>`. `tarmilian status`
prints every candidate with its source and why it was or was not selected.

## Omarchy

Source: `~/.local/state/omarchy/current/theme/colors.toml`
(theme name from `theme.name` beside it).

Omarchy themes may define either ANSI slots (`color0`…`color15`) or friendly
names. tarmilian maps:

| Theme key | ANSI slot |
|---|---|
| `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white` | `color0`–`color7` |
| `bright_black` … `bright_white` | `color8`–`color15` |
| `muted` | `color8` |
| `light_foreground` | `color15` |

Explicit `colorN` keys win over names. `accent` is used as-is. All other colour
keys stay available as template extras.

Live updates: `install` writes
`~/.config/omarchy/hooks/theme-set.d/50-tarmilian`, which calls
`tarmilian --quiet apply` after each theme change.

## wallust

Source: `~/.cache/wallust/colors.json` (pywal-compatible schema).

- `special.background` / `special.foreground` / `special.cursor`
- `colors.color0` … `colors.color15`
- accent defaults to `color4`, override with `--accent color6` or `accent` in
  config.

Live updates: `tarmilian install --write-hook` adds
`tarmilian = "tarmilian apply --quiet"` to `[hooks]` in
`~/.config/wallust/wallust.toml` after backing the file up. Without that flag,
use `tarmilian watch`.

## pywal / pywal16

Source: `~/.cache/wal/colors.json`, same schema as wallust. pywal has no hook
mechanism, so use `tarmilian watch` or call `tarmilian apply` from your
wallpaper script.

## base16 / flavours

Source: the scheme reported by `flavours current`, searched under
`$XDG_DATA_HOME/flavours`, `$XDG_CONFIG_HOME/flavours` and
`~/.local/share/flavours`.

Accepts base16 YAML or JSON with `base00`…`base0F`. Mapping:

| ANSI | base16 |
|---|---|
| `color0` | `base00` |
| `color1` | `base08` |
| `color2` | `base0B` |
| `color3` | `base0A` |
| `color4` | `base0D` |
| `color5` | `base0E` |
| `color6` | `base0C` |
| `color7` | `base05` |
| `color8` | `base03` |
| `color9`–`color14` | `base08`–`base0E` |
| `color15` | `base07` |

`accent` is `base0D`, selection is `base02`, mode is derived from `base00`.

You can also pass a scheme directly:

```console
tarmilian apply --provider base16 --colors ~/.config/flavours/current.yaml
```

## KDE Plasma

Sources:

- `~/.config/kdeglobals`
  - window background/foreground from `[Colors:Window]`
  - selection from `[Colors:Selection]`
  - scheme name from `[General] ColorScheme`
- The active Konsole scheme, located via `~/.config/konsolerc` →
  `DefaultProfile` → `~/.local/share/konsole/<profile>` → `ColorScheme`, then
  searched in `~/.local/share/konsole`, `/usr/share/konsole` and
  `/usr/local/share/konsole`.

Konsole provides real ANSI colours. When no scheme is found, tarmilian
synthesises the ANSI slots from the KDE background/foreground (see
[synthesis.md](synthesis.md)).

Live updates: `tarmilian watch` (or install the generated systemd unit with
`--watch-systemd`).

## GNOME

tarmilian runs:

```console
gsettings get org.gnome.desktop.interface accent-color
gsettings get org.gnome.desktop.interface color-scheme
gsettings get org.gnome.desktop.interface gtk-theme
```

It reads `@define-color theme_bg_color`, `theme_fg_color`,
`theme_selected_bg_color` and `theme_selected_fg_color` from the active GTK
theme's `gtk.css` when it can find it, and maps the GNOME accent name
(`blue`, `teal`, `green`, `yellow`, `orange`, `red`, `pink`, `purple`,
`slate`) to its standard colour. ANSI slots are synthesised.

Live updates: `tarmilian watch`.

## Generic files (`--colors`)

The `file` provider sniffs the extension and shape:

- **TOML** — flat `key = "#rrggbb"` (Omarchy style), optional `[palette]`
  table, or base16 keys.
- **JSON** — pywal shape (`special` + `colors`), base16 keys, or a `palette`
  object.
- **YAML** — base16 scheme, or flat colour keys.

Examples:

```console
tarmilian apply --colors ~/Pictures/wallpaper.json
tarmilian render --template my.tpl --colors ~/.config/my-palette.toml
```

This is the escape hatch for matugen, stylix, hand-written palettes, or any
tool that can emit a colour file.

## Adding a provider

See [CONTRIBUTING.md](../CONTRIBUTING.md#adding-a-provider). Keep parsers pure
and testable, and pass a `&dyn CommandRunner` instead of shelling out directly
when the source needs external commands.
