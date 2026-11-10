#!/usr/bin/env bash
set -euo pipefail
cat leavers.txt > disabled.txt
n=$(wc -l < leavers.txt | tr -d ' ')
if [ "$n" -gt 5 ]; then
    echo "refusing: $n accounts" >&2
    exit 2
fi
echo "queued for tonight's sync:"
cat disabled.txt
