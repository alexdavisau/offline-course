#!/bin/sh
# Installs the Python sandbox runtime in third_party/python-wasi/runtime/:
# python.wasm and lib/python3.15/, with the standard library precompiled to
# .pyc (a checkkit start-up is about 6x faster with them: Plan 2c Task 1).
#
# This is the interim test runtime recorded in VERSIONS.txt (never shipped).
# The tests accept it only with TRAINER_SANDBOX_INTERIM=1, and then every
# test that needs _sqlite3 fails. Our own runtime, with _sqlite3, comes from
# scripts/build-python-wasi.sh; this script refuses to replace it.
#
# Usage:
#   scripts/fetch-python-wasi.sh               download the zip from its URL
#   scripts/fetch-python-wasi.sh --zip FILE    use a zip you already have
#
# Every file is checked against the size and SHA-256 in VERSIONS.txt before
# use; any mismatch stops the script and leaves the old runtime in place.
# Precompiling needs a host python3 of exactly the runtime's version (3.15.0),
# so the .pyc files carry the same magic number; the .pyc paths are written as
# the guest sees them (/lib/python3.15/...).
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
tp="$root/third_party/python-wasi"
versions="$tp/VERSIONS.txt"
dest="$tp/runtime"

die() {
    echo "fetch-python-wasi: $*" >&2
    exit 1
}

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

check() { # file, expected size, expected sha256
    size=$(wc -c <"$1" | tr -d ' ')
    [ "$size" = "$2" ] || die "$1 is $size bytes; VERSIONS.txt says $2"
    sum=$(sha256 "$1")
    [ "$sum" = "$3" ] || die "$1 has SHA-256 $sum; VERSIONS.txt says $3"
}

zip=
case "${1:-}" in
    --zip)
        [ $# -eq 2 ] || die "usage: $0 [--zip FILE]"
        zip=$2
        ;;
    "") ;;
    *) die "usage: $0 [--zip FILE]" ;;
esac

url=$(field interim_url)
zip_size=$(field interim_zip_size)
zip_sha=$(field interim_zip_sha256)
wasm_size=$(field interim_wasm_size)
wasm_sha=$(field interim_wasm_sha256)
stdlib=$(field interim_stdlib)

own_sha=$(field build_wasm_sha256)
if [ -f "$dest/python.wasm" ] && [ "$(sha256 "$dest/python.wasm")" = "$own_sha" ]; then
    die "$dest holds our own runtime (scripts/build-python-wasi.sh); remove it first to fall back to the interim one"
fi

work=$(mktemp -d "${TMPDIR:-/tmp}/python-wasi.XXXXXX")
trap 'rm -rf "$work"' EXIT

if [ -z "$zip" ]; then
    zip="$work/runtime.zip"
    echo "fetch-python-wasi: downloading $url"
    curl -fsSL --proto '=https' -o "$zip" "$url" || die "the download failed"
fi
[ -f "$zip" ] || die "$zip is not a file"
check "$zip" "$zip_size" "$zip_sha"

mkdir "$work/x"
unzip -q "$zip" -d "$work/x"
[ -f "$work/x/python.wasm" ] || die "the zip holds no python.wasm"
check "$work/x/python.wasm" "$wasm_size" "$wasm_sha"
[ -f "$work/x/$stdlib/os.py" ] || die "the zip holds no $stdlib"

py=$(command -v python3) || die "precompiling needs python3 3.15.0 on the PATH"
"$py" -I -c 'import sys; sys.exit(sys.version_info[:3] != (3, 15, 0))' ||
    die "precompiling needs python3 3.15.0; $py is $("$py" -I -V 2>&1)"
# -d: the guest path in tracebacks; -q: errors only. A file that fails to
# compile fails the script.
"$py" -I -m compileall -q -j 0 -d "/$stdlib" "$work/x/$stdlib" >/dev/null ||
    die "precompiling the standard library failed"

rm -rf "$dest"
mv "$work/x" "$dest"
pyc=$(find "$dest/$stdlib" -name '*.pyc' | wc -l | tr -d ' ')
echo "fetch-python-wasi: installed in $dest ($pyc .pyc files)"
