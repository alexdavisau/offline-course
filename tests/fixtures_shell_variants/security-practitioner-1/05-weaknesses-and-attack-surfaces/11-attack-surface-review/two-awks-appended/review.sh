#!/usr/bin/env bash
set -euo pipefail
awk -F, '$3 < "2026-11-03" { print $1 }' inventory.csv > eol.txt
awk -F, '$4 == "" { print $1 }' inventory.csv > unmanaged.txt
awk -F, '$5 == "no" { print $1 }' inventory.csv >> unmanaged.txt
grep -v -E ' (ssh|https|dns|smtp)$' ports.txt | cut -d ' ' -f 1,2 | tr ' ' ':' > unapproved.txt
cat eol.txt unmanaged.txt unapproved.txt | cut -d : -f 1 | sort -u | wc -l > count.txt
