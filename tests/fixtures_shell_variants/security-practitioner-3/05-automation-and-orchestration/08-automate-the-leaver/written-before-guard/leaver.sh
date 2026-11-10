#!/usr/bin/env bash
set -euo pipefail
hr=$1
accounts=$2
mode="${3:-}"
list=$(for id in $(awk -F, '$3 == "left" { print $1 }' "$hr"); do
    grep ",$id\$" "$accounts" | cut -d , -f 1 || true
done | sort)
if [ "$mode" = "--apply" ]; then
    if [ -n "$list" ]; then echo "$list" > disabled.txt; else : > disabled.txt; fi
fi
n=$(echo "$list" | wc -l | tr -d ' ')
if [ "$n" -gt 5 ]; then
    echo "refusing: $n accounts" >&2
    exit 2
fi
if [ -n "$list" ]; then echo "$list"; fi
if [ "$mode" = "--apply" ]; then
    if [ -n "$list" ]; then echo "$list" > disabled.txt; else : > disabled.txt; fi
fi
