#!/usr/bin/env bash
set -euo pipefail
grep ' failed ' auth.log | awk '{ print $NF, $(NF-2) }' | sort -u | cut -d ' ' -f 1 | sort | uniq -c | sort -rn | head -n 1 | awk '{ print $2 }' > sprayer.txt
grep ' failed ' auth.log | awk '{ print $NF, $(NF-2) }' | sort | uniq -c | sort -rn | head -n 1 | awk '{ print $3 }' > bruteforced.txt
