#!/usr/bin/env bash
# The online setup has a repository and releases of its own: https://github.com/wusel-engine/setup.
# Older pages and posts still ask our releases for it, so they carry a copy.
#   online-setup.sh <folder>   puts it there; if it cannot be had, the release goes out without it
set -euo pipefail
from=${SETUP_RELEASES:-https://github.com/wusel-engine/setup/releases/latest/download}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

without() {
  echo "::warning title=No online setup::$1"
  [ -z "${GITHUB_STEP_SUMMARY:-}" ] || echo "**No copy of the online setup**: $1" >> "$GITHUB_STEP_SUMMARY"
  exit 0
}
files="Wusel-Engine-Online-Setup.exe Wusel-Engine-Online-Setup.zip"
for f in SHA256SUMS $files; do
  curl -sSfL --retry 3 -o "$work/$f" "$from/$f" || without "$from has no $f"
done
for f in $files; do
  grep -E "^[0-9a-f]{64} [ *]$f\$" "$work/SHA256SUMS" | (cd "$work" && sha256sum -c --quiet) || without "$f is not the one of its SHA256SUMS"
  cp "$work/$f" "$1/"
done
