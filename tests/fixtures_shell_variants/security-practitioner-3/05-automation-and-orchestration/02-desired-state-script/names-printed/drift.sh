#!/usr/bin/env bash
set -euo pipefail
drift=$(diff <(sort "$1") <(sort "$2") | grep '^>' | sed 's/^> //' | cut -d = -f 1 || true)
if [ -n "$drift" ]; then
    echo "$drift"
    exit 1
fi
exit 0
