#!/usr/bin/env bash
set -e
input=scans/tonight.txt
count=$(cat "$input" | wc -l)
echo "scans: $count" > summary.txt
echo done
