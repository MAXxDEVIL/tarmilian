# Releasing

Releases are cut from an annotated tag:

```console
git tag -a v0.1.1 -m "tarmilian 0.1.1"
git push origin v0.1.1
```

The tag must match the version in `Cargo.toml` and both PKGBUILDs. The CI
`version consistency` job checks the files on every push, and the release
workflow's `verify version` job rejects a mismatched tag before any binary is
built.

`.github/workflows/release.yml` then:

1. Cross-compiles static `x86_64` and `aarch64` musl binaries.
2. Publishes them (with `.sha256` files) to a GitHub release.
3. Builds release notes that name the current and previous release, followed
   by GitHub's generated changelog.
4. Optionally publishes to crates.io and PyPI, if enabled below.

## GitHub

Nothing to configure. The release is created with generated notes and the
binary tarballs. Update `CHANGELOG.md` before tagging.

## crates.io

Create an API token at <https://crates.io/settings/tokens> (scope:
`publish-update` only), then:

```console
gh secret set CARGO_REGISTRY_TOKEN
gh variable set PUBLISH_CRATES_IO --body true
```

## PyPI

1. Create the project on PyPI (or let the first upload create it).
2. Add a **trusted publisher** for this repository:
   - Owner: `MAXxDEVIL`
   - Repository: `tarmilian`
   - Workflow: `release.yml`
   - Environment: leave empty
3. Enable the job:

```console
gh variable set PUBLISH_PYPI --body true
```

The job builds a wheel with maturin and uploads it with OIDC — no PyPI token
is stored in the repository.

Until both variables are set, the publish jobs are skipped, so a release
always succeeds with the GitHub binaries.

## AUR

`PKGBUILD` builds from the tagged source archive and `PKGBUILD-bin` installs
the musl binary. After a release:

1. Bump `pkgver` and `pkgrel` in both files.
2. Refresh the checksums:

   ```console
   curl -fsSL -o /tmp/src.tar.gz \
     https://github.com/MAXxDEVIL/tarmilian/archive/v0.1.1.tar.gz
   sha256sum /tmp/src.tar.gz

   curl -fsSL \
     https://github.com/MAXxDEVIL/tarmilian/releases/download/v0.1.1/tarmilian-0.1.1-x86_64-unknown-linux-musl.tar.gz.sha256
   curl -fsSL \
     https://github.com/MAXxDEVIL/tarmilian/releases/download/v0.1.1/tarmilian-0.1.1-aarch64-unknown-linux-musl.tar.gz.sha256
   ```

3. Push to the AUR repositories (`tarmilian` and `tarmilian-bin`).

## Checklist

- [ ] `./scripts/check-versions.sh`
- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
      `cargo test`, `cargo deny check`
- [ ] `cargo +1.85.0 check --all-targets --locked`
- [ ] `CHANGELOG.md` has the new version and date
- [ ] `Cargo.toml`, `pyproject.toml` and both `PKGBUILD`s agree on the version
- [ ] A tag-triggered run is green
- [ ] The release contains both tarballs and checksums
