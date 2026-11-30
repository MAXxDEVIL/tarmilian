# Templates

Templates are plain text files with `{{ … }}` placeholders. They are rendered
with the current palette and written atomically to
`$XDG_STATE_HOME/tarmilian/current/<app>/<filename>`.

Built-in templates are copied to `~/.config/tarmilian/templates/` on install.
Edit those, not the generated files.

## Syntax

```
{{ <token> }}
{{ <token>_strip }}
{{ <token>_rgb }}
{{ mix <from> <to> <amount> }}
{{ mix_strip <from> <to> <amount> }}
{{ mix_rgb <from> <to> <amount> }}
```

The amount is a percentage (`20%`), a fraction (`0.2`) or a bare number
interpreted as percent (`20`). Mixing follows Omarchy's rounding exactly:
each channel is `floor(a * (1 - t) + b * t + 0.5)`, clamped to `0..=255`.

Formats:

| Form | Example |
|---|---|
| `hex` | `#f1396d` |
| `strip` | `f1396d` |
| `rgb` | `241,57,109` |

`rgb` is intended for ANSI escapes, e.g. Fastfetch:

```jsonc
"format": "\u001b[38;2;{{ accent_rgb }}m┌─────────────┐"
```

## Available tokens

Colours:

- `accent`
- `background`, `bg`, `foreground`, `fg`, `cursor`
- `selection`, `selection_background`, `selection_foreground`
- `color0` … `color15`
- `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white`
- `bright_black` … `bright_white`
- `muted`, `light_foreground`, `bright_fg`, `dark_foreground`,
  `dark_background`, `darker_background`, `lighter_background`
- every extra key the provider exposes (e.g. `orange`, `base0D`)

Strings:

- `mode` — `dark` or `light`
- `name` — human-readable palette name
- `provider` — `omarchy`, `wallust`, `pywal`, `base16`, `kde`, `gnome`, `file`

Unknown tokens are left untouched and reported as warnings. `tarmilian render
--strict` turns them into errors — useful in CI.

## Built-in templates

### Starship

`~/.config/starship.toml` is rendered from `starship.toml.tpl`. It defines a
`[palettes.theme]` table using direct colours and mixes:

```toml
palette = 'theme'

[palettes.theme]
color_fg0 = '{{ foreground }}'
color_bg1 = '{{ mix accent background 20% }}'
color_bg2 = '{{ mix accent background 40% }}'
color_bg3 = '{{ mix accent background 60% }}'
color_bg4 = '{{ mix accent background 75% }}'
```

Starship must be told to use the palette: `starship.toml` already sets
`palette = 'theme'`, so it follows the render automatically when the file is
relinked.

### Fastfetch

`~/.config/fastfetch/config.jsonc` is rendered from `fastfetch.jsonc.tpl`.
The default ships without a logo image so it works everywhere; add one:

```jsonc
"logo": {
    "source": "~/.config/tarmilian/logo.png",
    "type": "kitty",
    "height": 10
},
```

## Adding an app

No code required. Create a template and point a target at it:

```toml
# ~/.config/tarmilian/config.toml
[[apps.extra]]
name = "btop"
template = "btop.theme.tpl"          # relative to ~/.config/tarmilian/templates
target = "~/.config/btop/themes/tarmilian.theme"
```

Then `tarmilian install --app btop` (or re-run `tarmilian install`). The target
is backed up, linked to the generated file, and recorded in the manifest like
the built-ins.

If the app needs a directory to exist, tarmilian creates the target's parent
directory automatically. Nested targets (like Fastfetch's `config.jsonc`) are
supported directly — the reason tarmilian has its own renderer.

## Writing a good template

- Prefer semantic tokens (`accent`, `background`) over fixed `colorN` when the
  app supports it; the result survives more themes.
- Use `mix` to create surfaces rather than hard-coded dark shades.
- Quote hex values in TOML/JSON exactly as the app expects.
- Keep the template valid for *all* providers. Test with:

  ```console
  tarmilian render --template my.tpl --colors tests/fixtures/omarchy-red-monarch.toml
  tarmilian render --template my.tpl --colors tests/fixtures/gruvbox-dark.yaml
  ```

## Testing templates

`tarmilian render` does not touch the installation:

```console
tarmilian render --template ~/.config/tarmilian/templates/starship.toml.tpl --strict > /tmp/test.toml
```

The repository's golden renders live in `tests/snapshots/`; refresh them with
`UPDATE_SNAPSHOTS=1 cargo test`.
