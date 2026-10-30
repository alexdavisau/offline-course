#!/usr/bin/env bash
# macOS: a universal (arm64 + x86_64) binary, an unsigned-but-ad-hoc-signed .app, and a .dmg
# in dist/<version>/. Runs on a macOS CI runner (Task 12); not run on Linux.
# Usage: scripts/package/macos.sh [runtime-dir]
# The Python sandbox runtime is the first argument, else $PYTHON_WASI_RUNTIME, else
# third_party/python-wasi/runtime. Needs: rustup targets aarch64-apple-darwin and
# x86_64-apple-darwin, lipo, codesign and hdiutil (all on a macOS runner).
set -euo pipefail
cd "$(dirname "$0")/../.."
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
OUT="$PWD/dist/$VERSION"
RUNTIME="${1:-${PYTHON_WASI_RUNTIME:-third_party/python-wasi/runtime}}"
[ -f "$RUNTIME/python.wasm" ] || { echo "no python.wasm in $RUNTIME: pass the runtime dir or set PYTHON_WASI_RUNTIME" >&2; exit 1; }
mkdir -p "$OUT"

for t in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release --locked --bin trainer --target "$t"
done
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
APP="$STAGE/dmg/Offline Course.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources/python-wasi"
lipo -create -output "$APP/Contents/MacOS/trainer" target/aarch64-apple-darwin/release/trainer target/x86_64-apple-darwin/release/trainer
lipo -info "$APP/Contents/MacOS/trainer"
install -m 755 packaging/macos-launcher.sh "$APP/Contents/MacOS/offline-course"
sed "s/@VERSION@/$VERSION/g" packaging/Info.plist > "$APP/Contents/Info.plist"
# Task 5's lookup: <exe>/../Resources/python-wasi/runtime. The lessons go beside it, where the app looks (../Resources/modules).
cp -R "$RUNTIME" "$APP/Contents/Resources/python-wasi/runtime"
cp -R modules "$APP/Contents/Resources/modules"
find "$APP/Contents/Resources/modules" \( -name __pycache__ -o -name '*.pyc' -o -name .progress.json \) -prune -exec rm -rf {} +
# Apple Silicon refuses unsigned arm64 code; an ad-hoc signature satisfies that (no developer identity yet).
codesign --force --deep --sign - "$APP"
ln -s /Applications "$STAGE/dmg/Applications"

DMG="$OUT/trainer-$VERSION-macos-universal.dmg"
rm -f "$DMG"
hdiutil create -volname "Offline Course" -srcfolder "$STAGE/dmg" -ov -format UDZO "$DMG"
ls -l "$DMG"
