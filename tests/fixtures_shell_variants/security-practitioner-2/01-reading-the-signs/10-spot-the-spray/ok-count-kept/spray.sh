#!/usr/bin/env bash
set -euo pipefail
grep ' failed ' auth.log | awk '{ print $NF, $(NF-2) }' | sort -u | cut -d ' ' -f 1 | sort | uniq -c | sort -rn | head -n 1 > sprayer.txt
grep ' failed ' auth.log | awk '{ print $NF, $(NF-2) }' | sort | uniq -c | sort -rn | head -n 1 | awk '{ print $1, $3 }' > bruteforced.txt
