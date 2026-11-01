#!/usr/bin/env bash
# Writes dist/<version>/SHA256SUMS over every package file there. Run after the OS scripts
# (CI collects all three OSes' files into one dist/<version>/ first).
set -euo pipefail
cd "$(dirname "$0")/../.."
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
cd "dist/$VERSION"
rm -f SHA256SUMS
# WiX's debug file is never shipped (windows.ps1 already keeps it out of dist; this is the
# backstop), so it is in neither the release files nor SHA256SUMS.
rm -f ./*.wixpdb
if command -v sha256sum >/dev/null; then sha256sum trainer-"$VERSION"-* > SHA256SUMS; else shasum -a 256 trainer-"$VERSION"-* > SHA256SUMS; fi
cat SHA256SUMS
