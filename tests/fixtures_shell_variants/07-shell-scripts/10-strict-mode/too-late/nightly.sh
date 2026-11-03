#!/usr/bin/env bash
input=scans/tonight.txt
count=$(cat "$input" | wc -l)
echo "scans: $count" > summary.txt
set -euo pipefail
echo done
