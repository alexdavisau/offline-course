#!/usr/bin/env bash
# Builds our own Python sandbox runtime (CPython 3.15.0 for WASI with
# _sqlite3, SQLite 3.54.1: deploy/python-wasi.Dockerfile) on the Docker host
# and installs it in third_party/python-wasi/runtime/, replacing whatever is
# there (the interim runtime from scripts/fetch-python-wasi.sh included).
#
# Usage:
#   PYWASI_HOST=user@host scripts/build-python-wasi.sh
#
# PYWASI_HOST (required, no default) is the ssh target of a Docker host to
# build on.
#
# The build context is the Dockerfile and the source lines of VERSIONS.txt;
# the Dockerfile checks each download against them. The host keeps only the
# image python-wasi-build:3.15.0 and its build cache: the tree is streamed
# back by one `docker run --rm`. The built python.wasm must match the size
# and SHA-256 recorded as build_wasm_* in VERSIONS.txt, or nothing is
# installed: a build that differs is a new artefact, recorded deliberately.
# pipefail: a failed tar or ssh in a pipeline fails the script.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
tp="$root/third_party/python-wasi"
versions="$tp/VERSIONS.txt"
dest="$tp/runtime"
tag=python-wasi-build:3.15.0

die() {
    echo "build-python-wasi: $*" >&2
    exit 1
}

host=${PYWASI_HOST:-}
[ -n "$host" ] || die "PYWASI_HOST is not set: give the ssh target of a Docker host to build on, such as PYWASI_HOST=user@build-host"

field() {
    v=$(sed -n "s/^$1: //p" "$versions")
    [ -n "$v" ] || die "VERSIONS.txt has no $1"
    printf '%s\n' "$v"
}

sha256() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | cut -d' ' -f1
    else
        shasum -a 256 "$1" | cut -d' ' -f1
    fi
}

[ $# -eq 0 ] || die "usage: PYWASI_HOST=user@host $0 (or scripts/build-python-wasi-ci.sh to build with the local Docker)"
wasm_size=$(field build_wasm_size)
wasm_sha=$(field build_wasm_sha256)
lib_sha=$(field build_stdlib_sha256)

work=$(mktemp -d "${TMPDIR:-/tmp}/python-wasi-build.XXXXXX")
trap 'rm -rf "$work"' EXIT

mkdir -p "$work/ctx/deploy"
cp "$root/deploy/python-wasi.Dockerfile" "$work/ctx/deploy/"
grep -E '^(cpython|sqlite|wasi_sdk)_(url|sha256): ' "$versions" >"$work/ctx/sources.txt"
[ "$(wc -l <"$work/ctx/sources.txt" | tr -d ' ')" = 6 ] ||
    die "VERSIONS.txt needs a url and a sha256 for cpython, sqlite and wasi_sdk"

echo "build-python-wasi: building $tag on $host"
# No extended attributes: the classic builder refuses macOS ones. To a file
# first, so a tar failure is reported as such, not as a failed build.
COPYFILE_DISABLE=1 tar --no-xattrs -C "$work/ctx" -cf "$work/ctx.tar" deploy/python-wasi.Dockerfile sources.txt ||
    die "packing the build context failed"
ssh "$host" "docker build -f deploy/python-wasi.Dockerfile -t $tag -" <"$work/ctx.tar" ||
    die "the build failed"

echo "build-python-wasi: streaming the runtime tree back"
# To a file first, so a failed `docker run` can't leave a partial tree.
ssh "$host" "docker run --rm $tag tar -C /out -cf - python" >"$work/tree.tar" ||
    die "streaming the tree back failed"
mkdir "$work/x"
tar -x -C "$work/x" -f "$work/tree.tar" || die "the streamed tree is not a tar"
new="$work/x/python"
[ -f "$new/python.wasm" ] || die "the image holds no python.wasm"
[ -f "$new/lib/python3.15/os.py" ] || die "the image holds no lib/python3.15"

size=$(wc -c <"$new/python.wasm" | tr -d ' ')
sum=$(sha256 "$new/python.wasm")
if [ "$size" != "$wasm_size" ] || [ "$sum" != "$wasm_sha" ]; then
    die "the built python.wasm is $size bytes with SHA-256 $sum; VERSIONS.txt records $wasm_size and $wasm_sha"
fi
# The standard library's digest, as src/sandbox/runtime.rs computes it (the module doc's recipe).
# sha256sum and `shasum -a 256` print the same "<hex>  ./<path>" lines.
if command -v sha256sum >/dev/null 2>&1; then s256=(sha256sum); else s256=(shasum -a 256); fi
lib=$(cd "$new/lib" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 "${s256[@]}" | "${s256[@]}" | cut -d' ' -f1)
[ "$lib" = "$lib_sha" ] || die "the built lib/ has digest $lib; VERSIONS.txt records build_stdlib_sha256 $lib_sha"

rm -rf "$dest"
mv "$new" "$dest"
pyc=$(find "$dest/lib/python3.15" -name '*.pyc' | wc -l | tr -d ' ')
echo "build-python-wasi: installed in $dest ($pyc .pyc files)"
