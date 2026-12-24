#!/usr/bin/env bash
# List every placeholder number: each `GUESS` comment in the Rust source,
# as `file:line: text`.
#
# Usage: scripts/list-guesses.sh [path]
#   path  a file or folder to search instead of src/ (for example
#         src/creatures/undead or src/game/floors.rs)
#
# Placeholder numbers are marked GUESS in the code; this finds
# them, so the docs need no table.
set -euo pipefail

cd "$(dirname "$0")/.."
target="${1:-src}"

if [[ ! -e "$target" ]]; then
    echo "list-guesses: no such file or folder: $target" >&2
    exit 1
fi

# grep exits 1 when nothing matches; that is not an error here.
grep -rn --include='*.rs' -E '//.*\bGUESS\b' "$target" \
    | sed -E 's/^([^:]+:[0-9]+):[[:space:]]*/\1: /' || true
