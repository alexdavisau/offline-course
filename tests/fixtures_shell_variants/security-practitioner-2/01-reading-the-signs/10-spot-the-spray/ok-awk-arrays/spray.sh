#!/usr/bin/env bash
set -euo pipefail
awk '/ failed / && !seen[$NF " " $(NF-2)]++ { n[$NF]++ } END { for (a in n) print n[a], a }' auth.log | sort -rn | head -n 1 | cut -d ' ' -f 2 > sprayer.txt
grep ' failed ' auth.log | awk '{ print $NF, $(NF-2) }' | sort | uniq -c | sort -rn | head -n 1 | awk '{ print $3 }' > bruteforced.txt
