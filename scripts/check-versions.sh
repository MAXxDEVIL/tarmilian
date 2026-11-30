#!/usr/bin/env bash
# Keep Cargo.toml, both PKGBUILDs and the pushed tag in lockstep.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

cargo_version="$(awk -F'"' '/^version = / { print $2; exit }' Cargo.toml)"
if [[ -z $cargo_version ]]; then
  echo "could not read the version from Cargo.toml" >&2
  exit 1
fi

for file in PKGBUILD PKGBUILD-bin; do
  pkgver="$(sed -n 's/^pkgver=//p' "$file" | head -n1)"
  if [[ $pkgver != "$cargo_version" ]]; then
    echo "$file: pkgver '$pkgver' does not match Cargo.toml '$cargo_version'" >&2
    exit 1
  fi
done

# pyproject.toml normally uses dynamic = ["version"] (maturin reads Cargo.toml).
if grep -q '^version = ' pyproject.toml; then
  pyproject_version="$(awk -F'"' '/^version = / { print $2; exit }' pyproject.toml)"
  if [[ $pyproject_version != "$cargo_version" ]]; then
    echo "pyproject.toml: version '$pyproject_version' does not match Cargo.toml '$cargo_version'" >&2
    exit 1
  fi
fi

if [[ ${GITHUB_REF_TYPE:-} == tag ]]; then
  tag_version="${GITHUB_REF_NAME#v}"
  if [[ $tag_version != "$cargo_version" ]]; then
    echo "tag '$GITHUB_REF_NAME' does not match Cargo.toml '$cargo_version'" >&2
    exit 1
  fi
fi

echo "versions are consistent at $cargo_version"
