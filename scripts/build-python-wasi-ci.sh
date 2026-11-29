#!/usr/bin/env bash
# Builds our own Python sandbox runtime (see scripts/build-python-wasi.sh) with the LOCAL Docker
# instead of ssh to the Docker host, for CI. Same Dockerfile, same sources.txt, same classic builder, same
# size and SHA-256 check against VERSIONS.txt, same destination (third_party/python-wasi/runtime/).
# ALLOW_RUNTIME_HASH_MISMATCH=1 warns on a size/hash mismatch instead of failing.
# Usage: scripts/build-python-wasi-ci.sh [-o tarball]   (-o also writes the installed tree as a .tar.gz)
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
tp="$root/third_party/python-wasi"
versions="$tp/VERSIONS.txt"
dest="$tp/runtime"
tag=python-wasi-build:3.15.0
tarball=""
if [ "${1:-}" = "-o" ]; then tarball=${2:?usage: $0 [-o tarball]}; fi

die() { echo "build-python-wasi-ci: $*" >&2; exit 1; }
field() {
    v=$(sed -n "s/^$1: //p" "$versions")
    [ -n "$v" ] || die "VERSIONS.txt has no $1"
    printf '%s\n' "$v"
}

wasm_size=$(field build_wasm_size)
wasm_sha=$(field build_wasm_sha256)
lib_sha=$(field build_stdlib_sha256)
work=$(mktemp -d "${TMPDIR:-/tmp}/python-wasi-build.XXXXXX")
trap 'rm -rf "$work"' EXIT

mkdir -p "$work/ctx/deploy"
cp "$root/deploy/python-wasi.Dockerfile" "$work/ctx/deploy/"
grep -E '^(cpython|sqlite|wasi_sdk)_(url|sha256): ' "$versions" >"$work/ctx/sources.txt"
[ "$(wc -l <"$work/ctx/sources.txt" | tr -d ' ')" = 6 ] || die "VERSIONS.txt needs a url and a sha256 for cpython, sqlite and wasi_sdk"

echo "build-python-wasi-ci: building $tag"
# The classic builder, as on the Docker host (the Dockerfile is written for it); the context is piped in.
tar -C "$work/ctx" -cf "$work/ctx.tar" deploy/python-wasi.Dockerfile sources.txt
DOCKER_BUILDKIT=0 docker build -f deploy/python-wasi.Dockerfile -t "$tag" - <"$work/ctx.tar" || die "the build failed"

docker run --rm "$tag" tar -C /out -cf - python >"$work/tree.tar" || die "streaming the tree out failed"
mkdir "$work/x"
tar -x -C "$work/x" -f "$work/tree.tar"
new="$work/x/python"
[ -f "$new/python.wasm" ] || die "the image holds no python.wasm"
[ -f "$new/lib/python3.15/os.py" ] || die "the image holds no lib/python3.15"
size=$(wc -c <"$new/python.wasm" | tr -d ' ')
sum=$(sha256sum "$new/python.wasm" | cut -d' ' -f1)
if [ "$size" != "$wasm_size" ] || [ "$sum" != "$wasm_sha" ]; then
    msg="the built python.wasm is $size bytes with SHA-256 $sum; VERSIONS.txt records $wasm_size and $wasm_sha"
    # ALLOW_RUNTIME_HASH_MISMATCH=1: a measurement run may carry on and show the actual hash.
    if [ "${ALLOW_RUNTIME_HASH_MISMATCH:-0}" = 1 ]; then
        echo "::warning::$msg (ALLOW_RUNTIME_HASH_MISMATCH=1, continuing; expected $wasm_sha, actual $sum)"
    else
        die "$msg"
    fi
fi
# The standard library's digest, as src/sandbox/runtime.rs computes it: checked here so a build
# that does not reproduce fails in this job, not as a dozen sandbox test failures later.
lib=$(cd "$new/lib" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum | sha256sum | cut -d' ' -f1)
if [ "$lib" != "$lib_sha" ]; then
    msg="the built lib/ has digest $lib; VERSIONS.txt records build_stdlib_sha256 $lib_sha"
    if [ "${ALLOW_RUNTIME_HASH_MISMATCH:-0}" = 1 ]; then
        echo "::warning::$msg (ALLOW_RUNTIME_HASH_MISMATCH=1, continuing)"
    else
        die "$msg"
    fi
fi
rm -rf "$dest"
mv "$new" "$dest"
echo "build-python-wasi-ci: installed in $dest"
if [ -n "$tarball" ]; then
    tar -C "$dest" -czf "$tarball" .
    echo "build-python-wasi-ci: wrote $tarball"
fi
