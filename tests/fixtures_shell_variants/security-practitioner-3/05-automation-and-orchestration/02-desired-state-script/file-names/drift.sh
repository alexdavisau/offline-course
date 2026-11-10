#!/usr/bin/env bash
set -euo pipefail
drift=$(diff <(sort baseline.txt) <(sort current.txt) | grep '^>' | sed 's/^> //' || true)
if [ -n "$drift" ]; then
    echo "$drift"
    exit 1
fi
exit 0
