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
  cargo build --release --locked --bin trainer --bin offline-course --target "$t"
done
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
# The folder keeps the first name: dragged to Applications, it replaces an installed copy.
APP="$STAGE/dmg/Offline Course.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources/python-wasi"
lipo -create -output "$APP/Contents/MacOS/trainer" target/aarch64-apple-darwin/release/trainer target/x86_64-apple-darwin/release/trainer
lipo -info "$APP/Contents/MacOS/trainer"
# The main executable is a Mach-O program, not a script: a script's signature lives in its extended
# attributes, copying can drop them, and macOS then refuses every launch ("spawn failed,
# error=162: Codesigning issue", Phase 12). src/bin/offline-course.rs starts trainer beside it.
lipo -create -output "$APP/Contents/MacOS/offline-course" target/aarch64-apple-darwin/release/offline-course target/x86_64-apple-darwin/release/offline-course
sed "s/@VERSION@/$VERSION/g" packaging/Info.plist > "$APP/Contents/Info.plist"
# Task 5's lookup: <exe>/../Resources/python-wasi/runtime. The lessons go beside it, where the app looks (../Resources/modules).
cp -R "$RUNTIME" "$APP/Contents/Resources/python-wasi/runtime"
cp -R modules "$APP/Contents/Resources/modules"
find "$APP/Contents/Resources/modules" \( -name __pycache__ -o -name '*.pyc' -o -name .progress.json \) -prune -exec rm -rf {} +
# Apple Silicon refuses unsigned arm64 code; an ad-hoc signature satisfies that (no developer identity yet).
codesign --force --deep --sign - "$APP"
codesign --verify --deep --strict --verbose=2 "$APP"
for f in offline-course trainer; do
  file "$APP/Contents/MacOS/$f" | grep -q 'Mach-O universal' || { echo "$f is not a universal Mach-O program" >&2; exit 1; }
done
ln -s /Applications "$STAGE/dmg/Applications"

DMG="$OUT/trainer-$VERSION-macos-universal.dmg"
rm -f "$DMG"
hdiutil create -volname "Trainersaurus" -srcfolder "$STAGE/dmg" -ov -format UDZO "$DMG"
ls -l "$DMG"
