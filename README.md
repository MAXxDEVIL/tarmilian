# tarmilian

**Make your shell prompt and system info follow your desktop palette.**

tarmilian reads the palette your desktop already uses — Omarchy, wallust, pywal,
base16/flavours, KDE Plasma, GNOME, or any colour file you point it at — renders
theme-aware configs such as [Starship](https://starship.rs) and
[Fastfetch](https://github.com/fastfetch-cli/fastfetch), and keeps them in sync
on every theme change.

```console
$ tarmilian install
provider: omarchy (~/.local/state/omarchy/current/theme/colors.toml)
palette: Red Monarch [dark] accent #f1396d
starship: ~/.config/starship.toml -> ~/.local/state/tarmilian/current/starship/starship.toml
fastfetch: ~/.config/fastfetch/config.jsonc -> ~/.local/state/tarmilian/current/fastfetch/config.jsonc
installed Omarchy hook ~/.config/omarchy/hooks/theme-set.d/50-tarmilian
ready: Red Monarch [dark] via omarchy (2 apps)
```

[![CI](https://github.com/MAXxDEVIL/tarmilian/actions/workflows/ci.yml/badge.svg)](https://github.com/MAXxDEVIL/tarmilian/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/tarmilian.svg)](https://crates.io/crates/tarmilian)
[![PyPI](https://img.shields.io/pypi/v/tarmilian.svg)](https://pypi.org/project/tarmilian/)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

## Why

Every theme switch normally means editing Starship and Fastfetch by hand — or
running a renderer that only understands one desktop. tarmilian normalises all
of those palettes into one model, so a single template works on Omarchy,
wallust, pywal, base16, KDE and GNOME alike.

## Features

- **Provider-agnostic** — Omarchy, wallust, pywal/pywal16, base16/flavours,
  KDE Plasma (incl. the active Konsole ANSI scheme), GNOME (GTK theme +
  accent colour), and generic TOML/JSON/YAML files.
- **Safe install** — every target is backed up and recorded in a manifest;
  `uninstall` restores files, symlinks and hooks exactly as they were.
- **Atomic renders** — generated files are written to a temp file and renamed,
  so a half-written prompt config never breaks your shell.
- **Automatic updates** — an Omarchy `theme-set` hook re-renders on every theme
  change; wallust can call it from `[hooks]`; everything else can use
  `tarmilian watch` (polling, no daemon dependencies).
- **Editable templates** — built-in Starship/Fastfetch templates are copied to
  `~/.config/tarmilian/templates/`. Add more apps with a few lines of TOML.
- **Diagnosable** — `status` and `doctor` explain which provider won and why,
  and `apply --check` exits `4` on drift for CI or shell prompts.
- **No runtime dependencies** — a single Rust binary.

## Install

> The registry packages below are produced by the release workflow. Until the
> first crates.io / PyPI / AUR publication, use the prebuilt binaries, or build
> from source with `cargo install --path .`.

### Arch / Omarchy

```console
yay -S tarmilian          # or: paru -S tarmilian
```

### Cargo

```console
cargo install tarmilian --locked
```

### pip / uv (prebuilt wheel)

```console
uv tool install tarmilian   # or: pipx install tarmilian
```

### Prebuilt binaries

Download `tarmilian-<target>.tar.gz` from the
[latest release](https://github.com/MAXxDEVIL/tarmilian/releases), unpack it,
and put `tarmilian` somewhere on your `PATH`.

## Quick start

```console
tarmilian doctor      # what was detected, what is missing?
tarmilian install     # back up, render, link, install the hook
tarmilian status      # provider, palette, apps, drift
```

On an existing manual setup, adopt your templates instead of replacing them:

```console
tarmilian install --adopt
```

## Providers

| Provider | Source | Accent | Live updates |
|---|---|---|---|
| `omarchy` | `~/.local/state/omarchy/current/theme/colors.toml` | `accent` | `theme-set` hook (automatic) |
| `wallust` | `~/.cache/wallust/colors.json` | `color4` | `--write-hook` or `watch` |
| `pywal` | `~/.cache/wal/colors.json` | `color4` | `watch` |
| `base16` | current `flavours` scheme | `base0D` | `watch` |
| `kde` | `~/.config/kdeglobals` + Konsole profile | selection colour | `watch` |
| `gnome` | `gsettings` + GTK theme CSS | GNOME accent | `watch` |
| `file` | `--colors <toml\|json\|yaml>` | `accent`/`color4` | `watch` |

Auto-detection order is `omarchy → kde → gnome → wallust → pywal → base16`.
`--provider` and `--colors` always win. See [docs/providers.md](docs/providers.md)
for file formats and details.

> **GNOME and KDE do not expose a 16-colour ANSI palette.** tarmilian
> synthesises a coherent one from the background, foreground and accent (or
> reads the active Konsole scheme on KDE). See
> [docs/synthesis.md](docs/synthesis.md).

## Templates

Templates use the same `{{ … }}` syntax as Omarchy:

```toml
palette = 'theme'

[palettes.theme]
color_fg0 = '{{ foreground }}'
color_accent = '{{ accent }}'
color_bg1 = '{{ mix accent background 20% }}'
```

Available tokens:

| Token | Result | Example |
|---|---|---|
| `{{ accent }}` | `#rrggbb` | `#f1396d` |
| `{{ accent_strip }}` | `rrggbb` | `f1396d` |
| `{{ accent_rgb }}` | `r,g,b` for ANSI escapes | `241,57,109` |
| `{{ mix <from> <to> <n>% }}` | blended `#rrggbb` | `{{ mix accent background 20% }}` |
| `{{ mix_strip … }}` | blended bare hex | |
| `{{ mix_rgb … }}` | blended `r,g,b` | |
| `{{ mode }}` / `{{ name }}` / `{{ provider }}` | strings | `dark` |

Any key from the source palette is addressable: `color0`–`color15`,
`red`…`bright_white`, `background`, `foreground`, `cursor`, `selection`, and
theme-specific keys such as `orange` or `base0D`. Mixing uses the same rounding
as Omarchy, so output is byte-identical.

Edit the copies in `~/.config/tarmilian/templates/` — never the generated
files. See [docs/templates.md](docs/templates.md) for adding another app.

## Configuration

Everything is optional. `~/.config/tarmilian/config.toml`:

```toml
version = 1
provider = "auto"          # or omarchy | wallust | pywal | base16 | kde | gnome | file
# colors = "~/.cache/custom/colors.toml"
# accent = "color4"        # palette key or literal colour

[apply]
mode = "link"              # link (default) or copy

[watch]
interval_ms = 750

[apps.starship]
enabled = true
# template = "starship.toml.tpl"
# target = "~/.config/starship.toml"

[apps.fastfetch]
enabled = true

# Any other template + target pair:
# [[apps.extra]]
# name = "btop"
# template = "btop.theme.tpl"
# target = "~/.config/btop/themes/tarmilian.theme"
```

## Commands

```
tarmilian install    [--provider NAME] [--colors PATH] [--app APP]...
                     [--copy|--link] [--adopt] [--no-hook] [--write-hook]
                     [--watch-systemd] [--dry-run] [--force]
tarmilian uninstall  [--purge] [--dry-run]
tarmilian apply      [--provider …] [--colors PATH] [--app APP]...
                     [--check] [--dry-run] [--json]
tarmilian status     [--json]
tarmilian doctor     [--json]
tarmilian init       [--force] [--dry-run]
tarmilian render     --template PATH [--colors PATH] [--out PATH] [--strict] [--json]
tarmilian watch      [--once] [--interval MS]
tarmilian version    [--check] [--json]
```

Exit codes: `0` success · `1` usage · `2` provider/config error ·
`3` render error · `4` drift (`apply --check`).

`apply` is wallpaper-neutral and works without a desktop session, which makes
it suitable for CI and container builds.

### Update checks

`tarmilian version --check` makes one HTTPS request to the GitHub releases API
(through `curl`, falling back to `wget`) and reports whether a newer release
exists:

```console
$ tarmilian version --check
tarmilian 0.1.0
commit:   unknown
rustc:    1.85.0
license:  MIT
homepage: https://github.com/MAXxDEVIL/tarmilian
update:   up to date (checked 2026-12-01T09:30:00Z)
```

The result is cached for 24 hours in
`~/.local/state/tarmilian/update-check.json`. `tarmilian status` displays the
cached result without touching the network, and `--json` works with both forms.
A failed check exits `2`; `--json` still prints an `error` object.

## How it works

```
provider ──▶ Palette {bg, fg, cursor, selection, color0..15, accent, mode}
                  │
                  ▼
        template engine ({{ … }}, mix)
                  │
                  ▼
~/.local/state/tarmilian/current/<app>/<file>
                  │ symlink (or copy)
                  ▼
        ~/.config/starship.toml, ~/.config/fastfetch/config.jsonc, …
```

`~/.local/state/tarmilian/manifest.json` records every target, its original
kind (missing / file / symlink), backups, and installed hooks. State lives in
`$XDG_STATE_HOME`, so `~/.config` stays clean.

## Uninstall

```console
tarmilian uninstall           # restore backups, remove links and hooks
tarmilian uninstall --purge   # also delete templates, state and backups
```

## Development

```console
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
UPDATE_SNAPSHOTS=1 cargo test   # refresh golden renders
```

The test suite uses fake `HOME`/`XDG_*` trees, a mock `gsettings` runner, and
golden renders for Omarchy, Catppuccin and Gruvbox. See
[CONTRIBUTING.md](CONTRIBUTING.md), and [docs/releasing.md](docs/releasing.md)
for cutting a release.

## License

MIT © 2026 MAXxDEVIL
