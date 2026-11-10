#!/usr/bin/env bash
set -euo pipefail
drift=$(diff <(sort "$1") <(sort "$2") | grep '^>' | cut -c 3- || true)
if [ -n "$drift" ]; then
    echo "$drift"
    exit 1
fi
exit 0
