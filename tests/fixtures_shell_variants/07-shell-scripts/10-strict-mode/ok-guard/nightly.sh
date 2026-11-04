#!/usr/bin/env bash
input=scans/tonight.txt
[ -f "$input" ] || exit 1
count=$(cat "$input" | wc -l)
echo "scans: $count" > summary.txt
echo done
