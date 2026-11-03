#!/usr/bin/env bash
set -euo pipefail
input=scans/tonight.txt
count=$(cat "$input" | wc -l)
echo "scans: $count" > summary.txt
echo done
exit 1
