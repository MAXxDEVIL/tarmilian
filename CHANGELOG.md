# Changelog

All notable changes to this project are documented here. The format is based
on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `tarmilian version --check` reports whether a newer GitHub release exists,
  with a 24-hour cache and `--json` output. `status` shows the cached result
  without making a request.
- `doctor` reports whether `curl` or `wget` is available for the opt-in check.
- CI and release workflows verify that `Cargo.toml`, both PKGBUILDs and the
  pushed tag agree on the version. Release notes list the current and previous
  release before the generated changelog.

## [0.1.0] - 2026-11-30

### Added

- Palette providers for Omarchy, wallust, pywal/pywal16, base16/flavours,
  KDE Plasma (with Konsole ANSI schemes), GNOME (`gsettings` + GTK CSS) and
  generic TOML/JSON/YAML files.
- Provider auto-detection with a documented precedence and an override flag.
- Template engine compatible with Omarchy's `{{ … }}` syntax: direct colour
  tokens, `_strip`/`_rgb` modifiers, and `mix` with Omarchy-compatible rounding.
- Built-in Starship and Fastfetch templates, seeded into
  `~/.config/tarmilian/templates/` for editing.
- Atomic rendering into `$XDG_STATE_HOME/tarmilian/current/` with symlinked or
  copied targets.
- Manifest-based install/uninstall with per-target backups and exact restore.
- Omarchy `theme-set` hook, optional wallust `[hooks]` entry, and a systemd
  user unit for `tarmilian watch`.
- `apply --check` drift detection (exit code `4`), `--dry-run`, `--json`,
  `status`, and `doctor`.
- `install --adopt` migration for existing Omarchy themed templates.
- CI (fmt, clippy, tests, MSRV) and a release pipeline for musl binaries,
  crates.io, PyPI wheels via maturin, and AUR packaging.
