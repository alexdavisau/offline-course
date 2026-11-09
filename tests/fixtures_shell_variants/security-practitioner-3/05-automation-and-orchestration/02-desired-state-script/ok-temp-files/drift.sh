#!/usr/bin/env bash
set -euo pipefail
a=$(mktemp); b=$(mktemp); sort "$1" > "$a"; sort "$2" > "$b"
drift=$(diff "$a" "$b" | grep '^>' | sed 's/^> //' || true); rm -f "$a" "$b"
if [ -n "$drift" ]; then
    echo "$drift"
    exit 1
fi
exit 0
