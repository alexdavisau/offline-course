#!/usr/bin/env bash
if [ "$1" = manifest.txt ] || [ "$1" = 'Q3 report.txt' ]; then
    echo "found $1"
else
    echo "missing $1"
fi
