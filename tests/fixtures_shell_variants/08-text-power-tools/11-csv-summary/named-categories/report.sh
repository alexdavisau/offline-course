#!/usr/bin/env bash
set -euo pipefail
file="$1"
rows=$(awk -F, 'NR > 1 { print $1 }' "$file" | wc -l)
echo "Shipments: $rows"
for c in cold-chain general hazardous; do t=$(tr 'A-Z ' 'a-z-' < "$file" | awk -F, -v c="$c" '$3 == c { t += $5 } END { print t }'); echo "$c $t"; done
top=$(awk -F, 'NR > 1 { print $4, $1 }' "$file" | sort -rn | head -n 1)
kg=$(echo "$top" | awk '{ print $1 }')
id=$(echo "$top" | awk '{ print $2 }')
echo "Heaviest: $id ($kg kg)"
over=$(awk -F, 'NR > 1 && $5 > 50000 { print $1 }' "$file" | wc -l)
echo 'Over $500:' "$over"
tr 'A-Z ' 'a-z-' < "$file" | awk -F, 'NR > 1 { total[$3] += $5; n[$3]++ } END { for (c in total) printf "AVG %s %.2f\n", c, total[c] / n[c] / 100 }' | sort
