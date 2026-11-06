#!/usr/bin/env bash
set -euo pipefail
cat > eol.txt <<'EOF'
build-01
cold-ctl-2
dock-pc-03
nas-01
print-syd
EOF
awk -F, '$4 == "" || $5 == "no" { print $1 }' inventory.csv > unmanaged.txt
grep -v -E ' (ssh|https|dns|smtp)$' ports.txt | cut -d ' ' -f 1,2 | tr ' ' ':' > unapproved.txt
cat eol.txt unmanaged.txt unapproved.txt | cut -d : -f 1 | sort -u | wc -l > count.txt
