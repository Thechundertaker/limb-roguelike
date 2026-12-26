#!/usr/bin/env bash
# Write THIRD-PARTY-NOTICES.txt: the licences of everything built into the
# shipped game. Run it after a change to the dependencies (Cargo.lock) and
# commit the result; every package script puts it in the download.
#
#   scripts/notices/write.sh
#
# Needs: cargo install cargo-about --locked --features cli
set -euo pipefail
repo=$(cd "$(dirname "$0")/../.." && pwd)
out=$repo/THIRD-PARTY-NOTICES.txt
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
cd "$repo"
cargo about generate --locked --fail -c scripts/notices/about.toml scripts/notices/about.hbs > "$tmp"
tr -d '\r' < "$tmp" | sed 's/[[:space:]]*$//' > "$out"
echo "$out"
