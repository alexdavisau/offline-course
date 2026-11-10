#!/usr/bin/env bash
set -euo pipefail
drift=$(diff "$1" "$2" | grep '^>' | sed 's/^> //' || true)
if [ -n "$drift" ]; then
    echo "$drift"
    exit 1
fi
exit 0
