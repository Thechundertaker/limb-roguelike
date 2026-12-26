#!/usr/bin/env bash
# Raise the game's version and write its release notes from the patch notes.
#
#   scripts/bump.sh <version>        e.g. scripts/bump.sh 0.4.4
#
# Write patchnotes/<version>.txt first (plain text, for players; see
# CLAUDE.md "Version bumps and patch notes"). This script then:
#   - sets the version in Cargo.toml and Cargo.lock,
#   - writes docs/release-notes/v<version>.md from the patch notes (the
#     release workflow uses it for the GitHub release page), so the notes
#     are written once.
#
# Patch notes format it understands: a title line and its ==== underline
# (dropped), section titles underlined with ---- (become "## " headings),
# and everything else copied as it is.
set -euo pipefail

if [ $# -ne 1 ]; then
    echo "usage: $0 <version>" >&2
    exit 2
fi
version=${1#v}
if ! [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "not a version: $version (want e.g. 0.4.4)" >&2
    exit 2
fi
repo=$(cd "$(dirname "$0")/.." && pwd)
notes=$repo/patchnotes/$version.txt
if [ ! -f "$notes" ]; then
    echo "write $notes first (players' patch notes for $version)" >&2
    exit 1
fi

# Cargo.toml: the first version line is the package's own.
sed -i "0,/^version = \".*\"/s//version = \"$version\"/" "$repo/Cargo.toml"
# Cargo.lock: the version line right after the proteusamphitheatrum package's name.
if [ -f "$repo/Cargo.lock" ]; then
    sed -i "/^name = \"proteusamphitheatrum\"$/{n;s/^version = \".*\"/version = \"$version\"/}" "$repo/Cargo.lock"
fi

out=$repo/docs/release-notes/v$version.md
mkdir -p "$(dirname "$out")"
{
    echo "Proteusamphitheātrum for Windows 10 / 11, Linux and Android, 64-bit."
    echo
    echo "**To play on Windows:** download \`proteusamphitheatrum-$version-windows.zip\` below, unzip it anywhere and run \`proteusamphitheatrum.exe\`. Windows may show a \"Windows protected your PC\" notice because the exe is unsigned: choose \"More info\", then \"Run anyway\"."
    echo
    echo "**To play on Linux:** download \`proteusamphitheatrum-$version-linux.tar.gz\` below, then run \`tar xzf proteusamphitheatrum-$version-linux.tar.gz\`, \`cd proteusamphitheatrum-$version-linux\` and \`./proteusamphitheatrum\`. It needs a desktop with OpenGL and glibc 2.34 or newer (Ubuntu 22.04+, Debian 12+, Fedora 35+, Mint 21+, SteamOS)."
    echo
    echo "**To play on Android (8 or newer):** download \`proteusamphitheatrum-$version-android.apk\` below on the phone or tablet, open it and allow the install when Android asks. A newer version installs over an older one and keeps your run."
    echo
    echo "Every key, mouse and touch action is listed in \`CONTROLS.md\` inside the Windows and Linux downloads, and \`?\` shows the keys in the game."
    echo
    awk '
        NR == 1 && /^PATCH / { skip_rule = 1; next }
        skip_rule && /^=+$/ { skip_rule = 0; next }
        { skip_rule = 0 }
        { lines[++n] = $0 }
        END {
            i = 1
            while (i <= n && lines[i] == "") i++
            for (; i <= n; i++) {
                if (i < n && lines[i] != "" && lines[i + 1] ~ /^-+$/) {
                    print "## " lines[i]
                    i++
                } else {
                    print lines[i]
                }
            }
        }
    ' "$notes"
} > "$out"

echo "version $version: Cargo.toml, Cargo.lock, $out"
