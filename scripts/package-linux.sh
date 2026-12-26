#!/usr/bin/env bash
# Build the game for Linux x86_64 and pack it into a tar.gz.
#
#   package-linux.sh <repo-dir> <version> [out-dir]
#
# Produces <out-dir>/proteusamphitheatrum-<version>-linux.tar.gz (out-dir defaults to the
# current directory) holding one folder, proteusamphitheatrum-<version>-linux/, with the
# stripped `proteusamphitheatrum` binary, README.md, and CONTROLS.md / LICENSE /
# THIRD-PARTY-NOTICES.txt when the repo
# has them. A tarball, not a zip, so the binary keeps its executable bit.
#
# The binary links libc, libm, libgcc_s and libasound.so.2 (sound; every
# desktop has it); macroquad loads X11, Xi and GL at run time. Its glibc floor is the build machine's, so the
# release workflow builds on the oldest supported Ubuntu runner.
#
# Needs: cargo, strip, tar, and the -dev packages macroquad builds against
#        (libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev).
# Env:   CARGO_TARGET_DIR  where cargo builds (default: <repo-dir>/target)
set -euo pipefail

if [ $# -lt 2 ]; then
    echo "usage: $0 <repo-dir> <version> [out-dir]" >&2
    exit 2
fi
repo=$(cd "$1" && pwd)
version=$2
outdir=$(mkdir -p "${3:-.}" && cd "${3:-.}" && pwd)

for tool in cargo strip tar; do
    command -v "$tool" >/dev/null || { echo "missing tool: $tool" >&2; exit 1; }
done

export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$repo/target}
# Cargo.toml turns incremental builds on for fast test rebuilds; the shipped
# game is built without them.
export CARGO_INCREMENTAL=0

cargo build --release --locked --manifest-path "$repo/Cargo.toml"
bin=$CARGO_TARGET_DIR/release/proteusamphitheatrum

name=proteusamphitheatrum-$version-linux
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir "$stage/$name"
cp "$bin" "$stage/$name/proteusamphitheatrum"
strip "$stage/$name/proteusamphitheatrum"
chmod 755 "$stage/$name/proteusamphitheatrum"
cp "$repo/README.md" "$stage/$name/"
for optional in CONTROLS.md LICENSE THIRD-PARTY-NOTICES.txt; do
    if [ -f "$repo/$optional" ]; then
        cp "$repo/$optional" "$stage/$name/"
    fi
done

tarball=$outdir/$name.tar.gz
rm -f "$tarball"
tar -C "$stage" -czf "$tarball" "$name"
echo "$tarball"
