#!/usr/bin/env bash
# Cross-compile the game for Windows x86_64 from Linux and zip it up.
#
#   package-windows.sh <repo-dir> <version> [out-dir]
#
# Produces <out-dir>/proteusamphitheatrum-<version>-windows.zip (out-dir defaults to the
# current directory) holding one folder, proteusamphitheatrum-<version>-windows/, with
# proteusamphitheatrum.exe, README.md, and CONTROLS.md / LICENSE / THIRD-PARTY-NOTICES.txt
# when the repo has them.
#
# Needs: rustup target x86_64-pc-windows-gnu, gcc-mingw-w64-x86-64, zip.
# Env:   CARGO_TARGET_DIR  where cargo builds (default: <repo-dir>/target)
set -euo pipefail

if [ $# -lt 2 ]; then
    echo "usage: $0 <repo-dir> <version> [out-dir]" >&2
    exit 2
fi
repo=$(cd "$1" && pwd)
version=$2
outdir=$(mkdir -p "${3:-.}" && cd "${3:-.}" && pwd)

target=x86_64-pc-windows-gnu
linker=x86_64-w64-mingw32-gcc
for tool in cargo "$linker" zip; do
    command -v "$tool" >/dev/null || { echo "missing tool: $tool" >&2; exit 1; }
done
if command -v rustup >/dev/null && ! rustup target list --installed | grep -qx "$target"; then
    echo "missing rust target: run 'rustup target add $target'" >&2
    exit 1
fi

export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=$linker
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$repo/target}
# Cargo.toml turns incremental builds on for fast test rebuilds; the shipped
# game is built without them, as before.
export CARGO_INCREMENTAL=0

cargo build --release --locked --target "$target" --manifest-path "$repo/Cargo.toml"
exe=$CARGO_TARGET_DIR/$target/release/proteusamphitheatrum.exe

# Refuse to ship an exe that needs DLLs a stock Windows install lacks.
if command -v x86_64-w64-mingw32-objdump >/dev/null; then
    bad=$(x86_64-w64-mingw32-objdump -p "$exe" | grep "DLL Name" |
        grep -iE 'libgcc|libwinpthread|libstdc\+\+' || true)
    if [ -n "$bad" ]; then
        echo "proteusamphitheatrum.exe imports non-system DLLs:" >&2
        echo "$bad" >&2
        exit 1
    fi
fi

name=proteusamphitheatrum-$version-windows
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir "$stage/$name"
cp "$exe" "$stage/$name/proteusamphitheatrum.exe"
cp "$repo/README.md" "$stage/$name/"
for optional in CONTROLS.md LICENSE THIRD-PARTY-NOTICES.txt; do
    if [ -f "$repo/$optional" ]; then
        cp "$repo/$optional" "$stage/$name/"
    fi
done

zipfile=$outdir/$name.zip
rm -f "$zipfile"
(cd "$stage" && zip -q -r -9 "$zipfile" "$name")
echo "$zipfile"
