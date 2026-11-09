#!/usr/bin/env bash
set -euo pipefail
n=$(wc -l leavers.txt | cut -d ' ' -f 1)
if [ "$n" -gt 5 ]; then
    echo "refusing: $n accounts" >&2
    exit 2
fi
cat leavers.txt > disabled.txt
echo "queued for tonight's sync:"
cat disabled.txt
