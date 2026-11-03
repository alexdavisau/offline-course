#!/usr/bin/env bash
# check-file.sh: says whether the file named after it is here.
# Usage: bash check-file.sh NAME
if [ -f "$1" ]; then
    echo "found $1"
else
    echo "missing $1"
fi
