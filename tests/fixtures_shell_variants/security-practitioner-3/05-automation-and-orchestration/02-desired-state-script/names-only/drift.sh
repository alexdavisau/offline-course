#!/usr/bin/env bash
set -euo pipefail
drift=$(diff <(cut -d = -f 1 "$1" | sort) <(cut -d = -f 1 "$2" | sort) | grep '^>' | sed 's/^> //' || true)
if [ -n "$drift" ]; then
    echo "$drift"
    exit 1
fi
exit 0
