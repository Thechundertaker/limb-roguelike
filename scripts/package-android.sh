#!/usr/bin/env bash
# Build the game for Android and pack it into an APK.
#
#   package-android.sh <repo-dir> <version> [out-dir]
#
# Produces <out-dir>/proteusamphitheatrum-<version>-android.apk (out-dir
# defaults to the current directory), for Android 8.0 and newer. The app
# around the game is android/: a manifest, an icon and two small Java files,
# so the SDK's own tools build it and Gradle isn't needed.
#
# Needs: cargo with the rustup targets of ABIS, a JDK (17 or newer), openssl,
#        zip, and the Android SDK with build tools 35 or newer, a platform
#        and an NDK.
# Env:   ANDROID_HOME         where the SDK is
#        ANDROID_NDK_HOME     where the NDK is (default: the newest in the SDK)
#        ABIS                 processors to build for (default: arm64-v8a, all
#                             phones of the last years; x86_64 is for emulators)
#        ANDROID_SIGNING_KEY  the key that signs the app: PKCS#8 DER in base64.
#                             It belongs to android/signing-cert.pem. Android
#                             installs an update only over an app signed with
#                             the same key. Without it the script signs with a
#                             key it throws away: good for trying the APK out,
#                             never for publishing it.
#        CARGO_TARGET_DIR     where cargo builds (default: <repo-dir>/target)
set -euo pipefail

if [ $# -lt 2 ]; then
    echo "usage: $0 <repo-dir> <version> [out-dir]" >&2
    exit 2
fi
repo=$(cd "$1" && pwd)
version=$2
outdir=$(mkdir -p "${3:-.}" && cd "${3:-.}" && pwd)
# Nothing the build runs needs to see the key.
signing_key=${ANDROID_SIGNING_KEY:-}
unset ANDROID_SIGNING_KEY
min_sdk=26
target_sdk=35

IFS=. read -r major minor patch <<<"$version"
# Android compares this number, not the version's name.
version_code=$((major * 1000000 + minor * 1000 + patch))

newest() { printf '%s\n' "$@" | sort -V | tail -n 1; }

sdk=${ANDROID_HOME:?set ANDROID_HOME to the Android SDK}
tools=$(newest "$sdk"/build-tools/*)
android_jar=$(newest "$sdk"/platforms/android-*/android.jar)
ndk=${ANDROID_NDK_HOME:-$(newest "$sdk"/ndk/*)}
llvm=$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin
for tool in cargo javac openssl zip "$tools/aapt2" "$tools/d8" "$tools/zipalign" "$tools/apksigner" "$llvm/llvm-strip"; do
    command -v "$tool" >/dev/null || { echo "missing tool: $tool" >&2; exit 1; }
done
[ -f "$android_jar" ] || { echo "no Android platform in $sdk/platforms" >&2; exit 1; }

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$repo/target}
# The shipped game is built without incremental builds (see Cargo.toml).
export CARGO_INCREMENTAL=0

# An Android app loads the game as a library, and Cargo makes one only of a
# package that says so. This copy of the package does, so that desktop builds
# and tests don't build the game twice.
crate=$CARGO_TARGET_DIR/android-crate
mkdir -p "$crate"
cp "$repo/Cargo.lock" "$crate/"
{
    cat "$repo/Cargo.toml"
    printf '\n[lib]\npath = "%s"\ncrate-type = ["cdylib"]\n' "$repo/src/main.rs"
} >"$crate/Cargo.toml"

# The game, once for each kind of processor.
build_library() {
    local abi=$1 target
    case $abi in
        arm64-v8a) target=aarch64-linux-android ;;
        x86_64) target=x86_64-linux-android ;;
        *) echo "unknown ABI: $abi" >&2; exit 2 ;;
    esac
    local name
    name=CARGO_TARGET_$(tr 'a-z-' 'A-Z_' <<<"$target")
    # Newer phones have memory pages of 16 KB, and load only what is laid out
    # for them.
    env "${name}_LINKER=$llvm/$target$min_sdk-clang" \
        "${name}_RUSTFLAGS=-C link-arg=-Wl,-z,max-page-size=16384" \
        cargo build --release --locked --manifest-path "$crate/Cargo.toml" \
        --target "$target"
    mkdir -p "$stage/lib/$abi"
    "$llvm/llvm-strip" -o "$stage/lib/$abi/libproteusamphitheatrum.so" \
        "$CARGO_TARGET_DIR/$target/release/libproteusamphitheatrum.so"
}
for abi in ${ABIS:-arm64-v8a}; do
    build_library "$abi"
done

# The app around it.
mkdir "$stage/classes" "$stage/assets"
find "$repo/android/java" -name '*.java' -print0 |
    xargs -0 javac -Xlint:all,-options,-classfile -Werror --release 11 -cp "$android_jar" -d "$stage/classes"
find "$stage/classes" -name '*.class' -print0 |
    xargs -0 "$tools/d8" --release --min-api "$min_sdk" --lib "$android_jar" --output "$stage"
cp "$repo/LICENSE" "$repo/THIRD-PARTY-NOTICES.txt" "$stage/assets/"
"$tools/aapt2" compile --dir "$repo/android/res" -o "$stage/res.zip"
"$tools/aapt2" link -o "$stage/app.apk" -I "$android_jar" -A "$stage/assets" \
    --manifest "$repo/android/AndroidManifest.xml" \
    --min-sdk-version "$min_sdk" --target-sdk-version "$target_sdk" \
    --version-code "$version_code" --version-name "$version" "$stage/res.zip"
# The library is stored as it is (-0), so that Android can load it from inside
# the APK.
(cd "$stage" && zip -q app.apk classes.dex && zip -q -0 -r app.apk lib)
"$tools/zipalign" -P 16 -f 4 "$stage/app.apk" "$stage/aligned.apk"

if [ -n "$signing_key" ]; then
    base64 -d <<<"$signing_key" >"$stage/key.pk8"
    cert=$repo/android/signing-cert.pem
else
    echo "No ANDROID_SIGNING_KEY: signing with a key that is thrown away." >&2
    cert=$stage/cert.pem
    openssl req -x509 -newkey rsa:2048 -nodes -days 365 -subj "/CN=Trying it out" \
        -keyout "$stage/key.pem" -out "$cert" 2>/dev/null
    openssl pkcs8 -topk8 -nocrypt -in "$stage/key.pem" -outform DER -out "$stage/key.pk8"
fi
apk=$outdir/proteusamphitheatrum-$version-android.apk
"$tools/apksigner" sign --key "$stage/key.pk8" --cert "$cert" --out "$apk" "$stage/aligned.apk"
"$tools/apksigner" verify --verbose "$apk" >&2
rm -f "$apk.idsig"
echo "$apk"
