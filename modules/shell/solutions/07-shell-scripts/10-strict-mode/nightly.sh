#!/usr/bin/env bash
set -euo pipefail
# nightly.sh: counts tonight's scans into summary.txt, then says done.
input=scans/tonight.txt
count=$(cat "$input" | wc -l)
echo "scans: $count" > summary.txt
echo done
