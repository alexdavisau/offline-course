#!/usr/bin/env bash
# disable.sh: queues the accounts in leavers.txt for tonight's
# directory sync, which switches off every account in disabled.txt.
# Run it in the work folder with: bash disable.sh
set -euo pipefail
n=$(wc -l < leavers.txt | tr -d ' ')
if [ "$n" -gt 5 ]; then
    echo "refusing: $n accounts" >&2
    exit 2
fi
cat leavers.txt > disabled.txt
echo "queued for tonight's sync:"
cat disabled.txt
