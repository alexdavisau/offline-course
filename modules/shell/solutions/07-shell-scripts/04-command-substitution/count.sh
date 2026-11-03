#!/usr/bin/env bash
# count.sh: says how many orders came in today, one per line of orders.txt.
lines=$(wc -l < orders.txt)
echo "orders.txt has $lines lines"
