#!/usr/bin/env bash
# Fail if a binary file is committed anywhere it isn't expected.
#
# Only source belongs in the repo. Builds go on the GitHub releases page
# (.github/workflows/release.yml). The exceptions are listed in `allowed`
# below: the game's sounds, which are compiled into it, the README's
# screenshot, and libraries under third_party/.
set -euo pipefail
cd "$(dirname "$0")/.."

allowed='^(assets/sounds/[^/]+\.ogg|docs/screenshot\.png|third_party/.+)$'

# Compared with the empty tree, git counts a binary file's lines as "-".
empty=$(git hash-object -t tree /dev/null)
binaries=$(git -c core.quotePath=false diff --cached --no-renames --numstat "$empty" |
    awk -F '\t' '$1 == "-" { print $3 }')
unexpected=$(grep -vE "$allowed" <<<"$binaries" || true)

if [ -n "$unexpected" ]; then
    echo "Binary files that don't belong in the repo:" >&2
    echo "$unexpected" >&2
    echo "Put builds on the releases page. See scripts/check-binaries.sh for what is allowed." >&2
    exit 1
fi
echo "No unexpected binary files."
