#!/usr/bin/env bash
# Build release notes that name the current and previous release, then append
# GitHub's generated changelog.
set -euo pipefail

tag="${1:-${GITHUB_REF_NAME:-}}"
if [[ -z $tag ]]; then
  echo "usage: $0 <tag>" >&2
  exit 1
fi
repo="${GITHUB_REPOSITORY:?GITHUB_REPOSITORY is required}"
current="${tag#v}"

previous=""
if ! previous="$(git describe --tags --abbrev=0 "${tag}^" 2>/dev/null)"; then
  previous=""
fi

args=(--method POST "repos/${repo}/releases/generate-notes" -f "tag_name=${tag}")
if [[ -n $previous ]]; then
  args+=(-f "previous_tag_name=${previous}")
fi
notes="$(gh api "${args[@]}" --jq .body)"

{
  printf '# tarmilian %s\n\n' "$current"
  printf '**Current:** `%s`  \n' "$current"
  if [[ -n $previous ]]; then
    printf '**Previous:** [`%s`](https://github.com/%s/releases/tag/%s)\n\n' \
      "$previous" "$repo" "$previous"
  else
    printf '**Previous:** none (first release)\n\n'
  fi
  printf '%s\n' "$notes"
} > release-notes.md

cat release-notes.md
