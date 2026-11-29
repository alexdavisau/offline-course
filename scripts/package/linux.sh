#!/usr/bin/env bash
# Builds the Linux packages into dist/<version>/: for x86_64 and aarch64, a .tar.gz, a .deb
# and an .rpm, then SHA256SUMS. Usage: scripts/package/linux.sh [runtime-dir]
# The Python sandbox runtime is the first argument, else $PYTHON_WASI_RUNTIME, else
# third_party/python-wasi/runtime (falling back to the main checkout's, as gates10.sh does).
# LINUX_ARCHES overrides the architectures built (default "x86_64 aarch64").
# Packages ship the lessons too (modules/), found by the app without --modules.
# Needs: cargo-zigbuild and zig, cargo-deb, cargo-generate-rpm, and both Rust targets.
# glibc 2.28 is the floor: zigbuild links against it, and the script checks the result.
set -euo pipefail
cd "$(dirname "$0")/../.."
ROOT="$PWD"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
OUT="$ROOT/dist/$VERSION"
ARCHES="${LINUX_ARCHES:-x86_64 aarch64}"
TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT/target}"

RUNTIME="${1:-${PYTHON_WASI_RUNTIME:-third_party/python-wasi/runtime}}"
if [ ! -f "$RUNTIME/python.wasm" ]; then
  MAIN="$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")"
  [ -f "$MAIN/third_party/python-wasi/runtime/python.wasm" ] && RUNTIME="$MAIN/third_party/python-wasi/runtime"
fi
[ -f "$RUNTIME/python.wasm" ] || { echo "no python.wasm in $RUNTIME: pass the runtime dir or set PYTHON_WASI_RUNTIME" >&2; exit 1; }

# The deb and rpm metadata in Cargo.toml read the runtime from this fixed spot.
STAGE="$ROOT/target/package-stage/python-wasi"
rm -rf "$STAGE"; mkdir -p "$STAGE"
cp -a "$RUNTIME" "$STAGE/runtime"
# The lessons, without build leftovers.
MODSTAGE="$ROOT/target/package-stage/modules"
rm -rf "$MODSTAGE"; cp -a modules "$MODSTAGE"
find "$MODSTAGE" \( -name __pycache__ -o -name '*.pyc' -o -name .progress.json \) -prune -exec rm -rf {} +

mkdir -p "$OUT"
rm -f "$OUT"/trainer-"$VERSION"-linux-* "$OUT/SHA256SUMS"

for arch in $ARCHES; do
  target="$arch-unknown-linux-gnu"
  echo "== $arch: build"
  CARGO_PROFILE_RELEASE_STRIP=symbols cargo zigbuild --release --locked --bin trainer --target "$target.2.28"
  bin="$TARGET_DIR/$target/release/trainer"

  echo "== $arch: glibc floor"
  top="$(readelf -sW --dyn-syms "$bin" | grep -o 'GLIBC_[0-9.]*' | sort -uV | tail -1)"
  echo "$arch highest symbol version: $top"
  [ "$(printf '%s\nGLIBC_2.28\n' "$top" | sort -V | tail -1)" = GLIBC_2.28 ] || { echo "glibc floor exceeded" >&2; exit 1; }

  echo "== $arch: tar.gz"
  name="trainer-$VERSION-linux-$arch"
  tmp="$(mktemp -d)"
  mkdir -p "$tmp/$name"
  install -m 755 "$bin" "$tmp/$name/trainer"
  mkdir -p "$tmp/$name/python-wasi"
  cp -a "$RUNTIME" "$tmp/$name/python-wasi/runtime"
  cp -a "$MODSTAGE" "$tmp/$name/modules"
  cp LICENSE README.md "$tmp/$name/"
  tar --owner=0 --group=0 --numeric-owner -C "$tmp" -czf "$OUT/$name.tar.gz" "$name"
  rm -rf "$tmp"

  echo "== $arch: deb"
  cargo deb --no-build --no-strip --target "$target" -o "$OUT/trainer-$VERSION-linux-$arch.deb"
  # The tree under each asset glob must survive whole: cargo-deb 2.12.0 kept only each file's
  # parent folder (ci-measure-3), so the app found no module.toml and no runtime lib/.
  # Every staged file must appear at its own path in the package.
  # tar -t prints one whole path per line; dpkg-deb -c's columns split paths with spaces.
  listing="$(dpkg-deb --fsys-tarfile "$OUT/trainer-$VERSION-linux-$arch.deb" | tar -t | sed 's|^\./||')"
  for sub in modules python-wasi/runtime; do
    want="$(cd "$ROOT/target/package-stage/$sub" && find . -type f | sed "s|^\./|usr/share/offline-course/$sub/|" | LC_ALL=C sort)"
    missing="$(LC_ALL=C comm -23 <(printf '%s\n' "$want") <(printf '%s\n' "$listing" | LC_ALL=C sort))"
    [ -z "$missing" ] || { echo "deb lacks staged files under $sub, e.g.:" >&2; printf '%s\n' "$missing" | head -5 >&2; exit 1; }
  done

  echo "== $arch: rpm"
  cargo generate-rpm --target "$target" --arch "$arch" --auto-req disabled --payload-compress gzip -o "$OUT/trainer-$VERSION-linux-$arch.rpm"
done

bash scripts/package/sums.sh
ls -l "$OUT"
