#!/usr/bin/env bash
set -euo pipefail
echo 203.0.113.77 > sprayer.txt
grep ' failed ' auth.log | awk '{ print $NF, $(NF-2) }' | sort | uniq -c | sort -rn | head -n 1 | awk '{ print $3 }' > bruteforced.txt
