#!/usr/bin/env bash
# Builds Zakuro with this repo's Superstar Saga patch on Linux and macOS (scripts/build-zakuro.ps1 is the one for Windows).
# Downloads fearkov/zakuro at the version the patch was made for, applies zakuro-patch/superstar-saga.patch and builds it:
#   scripts/build-zakuro.sh [--source-only] [cargo options, like --target x86_64-apple-darwin]
# --source-only stops after the patch. The result is zakuro/target/release/zakuro. No game files are involved.
set -euo pipefail
tag=v0.2.33
repo="$(cd "$(dirname "$0")/.." && pwd)"
patch="$repo/zakuro-patch/superstar-saga.patch"
zakuro="$repo/zakuro"

source_only=no
if [ "${1:-}" = --source-only ]; then
    source_only=yes
    shift
fi
for tool in git cargo; do
    command -v "$tool" >/dev/null || { echo "MISSING: $tool. Install it first (see README.md)." >&2; exit 1; }
done

if [ ! -d "$zakuro" ]; then
    echo "Downloading Zakuro $tag..."
    git -c advice.detachedHead=false clone --config core.autocrlf=false --depth 1 --branch "$tag" https://github.com/fearkov/zakuro.git "$zakuro"
fi
cd "$zakuro"
if git apply --reverse --check "$patch" 2>/dev/null; then
    echo "The Superstar Saga patch is already applied."
else
    if ! git apply --check "$patch" 2>/dev/null; then
        # an older version of the patch: back to plain Zakuro first (the build cache in target stays)
        echo "Replacing an older Superstar Saga patch..."
        git checkout -- .
        git clean -fdq
        git apply --check "$patch" || { echo "The patch doesn't apply. Delete the zakuro folder and run this again." >&2; exit 1; }
    fi
    git apply "$patch"
    echo "Applied the Superstar Saga patch."
fi
[ "$source_only" = no ] || exit 0

echo "Building (the first time takes several minutes)..."
cargo build --release -p zakuro "$@"
echo "Done: $zakuro/target/release/zakuro"
