#!/usr/bin/env bash
# review.sh: Larkspur's attack-surface review.
# Run it in the work folder with: bash review.sh
# It reads inventory.csv and ports.txt, and writes four files:
#   eol.txt         hosts whose support ended before 2026-11-03
#   unmanaged.txt   hosts with no owner, or with managed set to no
#   unapproved.txt  host:port for each service that isn't approved
#   count.txt       (stretch) how many different hosts the three list
set -euo pipefail

# ISO dates compare correctly as text. The header's "support_ends" isn't
# before 2026-11-03, so it never prints.
awk -F, '$3 < "2026-11-03" { print $1 }' inventory.csv > eol.txt

# An empty owner, or managed = no; one awk, so each host prints once.
awk -F, '$4 == "" || $5 == "no" { print $1 }' inventory.csv > unmanaged.txt

# The service is the last word on the line: anchor it with $, so a host
# named after a service (dns-01) isn't dropped too.
grep -v -E ' (ssh|https|dns|smtp)$' ports.txt | cut -d ' ' -f 1,2 | tr ' ' ':' > unapproved.txt

# Stretch: each host once, the port cut off unapproved.txt's lines.
cat eol.txt unmanaged.txt unapproved.txt | cut -d : -f 1 | sort -u | wc -l > count.txt
