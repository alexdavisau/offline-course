#!/usr/bin/env bash
set -euo pipefail
inj="(%27|')( |\+|%20|--)|union( |\+|%20)select"
trav='(\.|%2e)(\.|%2e)(/|%2f)'
grep -iE "$inj|$trav" access.log | cut -d ' ' -f 1 | sort -u > attackers.txt
echo $(( $(grep -c -F '../' access.log) + $(grep -c -i '%2e%2e%2f' access.log) )) > traversal.txt
grep ' failed ' auth.log | awk '{ print $NF, $(NF-2) }' | sort -u | cut -d ' ' -f 1 | sort | uniq -c | sort -rn | head -n 1 | awk '{ print $2 }' > sprayer.txt
ip=$(cat sprayer.txt)
grep ' ok for ' auth.log | awk '{ print $NF, $1 }' | grep "^$ip " | head -n 1 | cut -d ' ' -f 2 > first-success.txt
busiest=$(cut -d ' ' -f 1 access.log | sort | uniq -c | sort -rn | head -n 1 | awk '{ print $2 }')
grep "^$busiest " access.log | head -n 1 | cut -d '"' -f 6 > ua.txt
