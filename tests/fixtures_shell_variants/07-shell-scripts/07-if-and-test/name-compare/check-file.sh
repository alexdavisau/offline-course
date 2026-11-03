#!/usr/bin/env bash
if [ "$1" = nothere.txt ]; then
    echo "missing $1"
else
    echo "found $1"
fi
