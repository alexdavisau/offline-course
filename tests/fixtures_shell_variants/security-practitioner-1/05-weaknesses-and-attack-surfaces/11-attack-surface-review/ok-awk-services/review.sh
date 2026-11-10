#!/usr/bin/env bash
set -euo pipefail
awk -F, '$3 < "2026-11-03" { print $1 }' inventory.csv > eol.txt
awk -F, '$4 == "" || $5 == "no" { print $1 }' inventory.csv > unmanaged.txt
awk '$3 != "ssh" && $3 != "https" && $3 != "dns" && $3 != "smtp" { print $1 ":" $2 }' ports.txt > unapproved.txt
cat eol.txt unmanaged.txt unapproved.txt | cut -d : -f 1 | sort -u | wc -l > count.txt
