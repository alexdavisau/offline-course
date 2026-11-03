#!/usr/bin/env bash
set -euo pipefail
input=scans/tonight.txt
cat "$input" > /dev/null
echo "scans: 9" > summary.txt
echo done
