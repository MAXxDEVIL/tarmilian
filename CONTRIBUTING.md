# Contributing to tarmilian

Thanks for helping! Bug reports, provider fixtures and template ideas are all
welcome.

## Development setup

- Rust stable (the pinned toolchain in `rust-toolchain.toml`, currently 1.85+)
- Linux with a desktop palette if you want to test providers end to end

```console
git clone https://github.com/MAXxDEVIL/tarmilian
cd tarmilian
cargo build
cargo test
```

Before sending a PR:

```console
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Golden renders live in `tests/snapshots/`. If you intentionally change a
template, refresh them with:

```console
UPDATE_SNAPSHOTS=1 cargo test
```

and review the diff before committing.

## Adding a provider

1. Add a parser in `src/palette/` that returns a `Palette`. Reuse
   `synth::ansi_from_base` when the source does not expose a full ANSI palette.
2. Add a `ProviderKind` variant and wire detection in `src/palette/detect.rs`.
3. Add a fixture under `tests/fixtures/` and parser tests in
   `tests/palette_parsers.rs`.
4. Add a snapshot render in `tests/render_snapshots.rs` if the provider
   changes how tokens resolve.
5. Document the source path and live-update story in `docs/providers.md` and
   the README table.

Desktop integrations must be testable without the desktop: take a
`&dyn CommandRunner` for external commands and use `MockRunner` in tests.

## Adding an app template

Built-in apps live in `src/assets/` and are registered in `src/apps.rs`.
Third-party apps do not need code: they can be declared in `config.toml` with
`[[apps.extra]]` (see [docs/templates.md](docs/templates.md)).

## Commit style

Short imperative subject lines (`render nested fastfetch paths`), one logical
change per commit. Separate refactors from behaviour changes.

## Releasing

Maintainers: see [docs/releasing.md](docs/releasing.md) for tagging, crates.io,
PyPI and AUR steps.

## Reporting bugs

Use the issue form and include:

- `tarmilian version`
- `tarmilian doctor --json`
- `tarmilian status --json`
- the provider and palette file (redact anything private)

## License

By contributing you agree that your work is licensed under the MIT license.
