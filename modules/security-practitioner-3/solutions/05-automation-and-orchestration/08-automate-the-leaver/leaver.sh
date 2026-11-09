#!/usr/bin/env bash
# leaver.sh: finds the accounts of people who have left, for tonight's
# directory sync to switch off.
# Usage: bash leaver.sh HR_EXPORT ACCOUNTS [--apply]
# Prints the accounts, sorted, one per line. Changes nothing unless the
# third argument is --apply: then it also writes them to disabled.txt.
# Refuses, with exit code 2, when more than 5 accounts would go.
set -euo pipefail
hr=$1
accounts=$2
mode="${3:-}"

list=$(for id in $(awk -F, '$3 == "left" { print $1 }' "$hr"); do
    grep ",$id\$" "$accounts" | cut -d , -f 1 || true
done | sort)

n=$(echo "$list" | wc -l | tr -d ' ')
if [ "$n" -gt 5 ]; then
    echo "refusing: $n accounts" >&2
    exit 2
fi

if [ -n "$list" ]; then
    echo "$list"
fi
if [ "$mode" = "--apply" ]; then
    if [ -n "$list" ]; then
        echo "$list" > disabled.txt
    else
        : > disabled.txt
    fi
fi
