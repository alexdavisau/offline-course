#!/usr/bin/env bash
# Writes dist/<version>/SHA256SUMS over every package file there. Run after the OS scripts
# (CI collects all three OSes' files into one dist/<version>/ first).
set -euo pipefail
cd "$(dirname "$0")/../.."
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
cd "dist/$VERSION"
rm -f SHA256SUMS
if command -v sha256sum >/dev/null; then sha256sum trainer-"$VERSION"-* > SHA256SUMS; else shasum -a 256 trainer-"$VERSION"-* > SHA256SUMS; fi
cat SHA256SUMS
