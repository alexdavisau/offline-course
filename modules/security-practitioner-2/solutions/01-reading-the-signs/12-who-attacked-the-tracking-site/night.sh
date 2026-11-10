#!/usr/bin/env bash
# night.sh: who attacked the tracking site on the night of 31 October?
# Run it in the work folder with: bash night.sh
# It reads access.log and auth.log, and writes five files:
#   attackers.txt      each address that sent an injection or traversal attempt
#   traversal.txt      how many requests were traversal attempts
#   sprayer.txt        the address that failed against the most different accounts
#   first-success.txt  the timestamp of that address's first successful sign-in
#   ua.txt             (stretch) the user agent of the address with the most requests
set -euo pipefail

# The two rules, in double quotes since one holds a '.
inj="(%27|')( |\+|%20|--)|union( |\+|%20)select"
trav='(\.|%2e)(\.|%2e)(/|%2f)'

# A request that is both counts once: one grep with both patterns.
grep -iE "$inj|$trav" access.log | cut -d ' ' -f 1 | sort -u > attackers.txt

# grep counts lines, so a request holding ../ twice counts once.
grep -iE "$trav" access.log | wc -l > traversal.txt

grep ' failed ' auth.log | awk '{ print $NF, $(NF-2) }' | sort -u | cut -d ' ' -f 1 | sort | uniq -c | sort -rn | head -n 1 | awk '{ print $2 }' > sprayer.txt

# The log is in time order, so the first line is the first success. "^$ip "
# matches the address only, not a longer one that starts the same way.
ip=$(cat sprayer.txt)
grep ' ok for ' auth.log | awk '{ print $NF, $1 }' | grep "^$ip " | head -n 1 | cut -d ' ' -f 2 > first-success.txt

# Stretch: the busiest address, then the sixth "-separated field of its first line.
busiest=$(cut -d ' ' -f 1 access.log | sort | uniq -c | sort -rn | head -n 1 | awk '{ print $2 }')
grep "^$busiest " access.log | head -n 1 | cut -d '"' -f 6 > ua.txt
