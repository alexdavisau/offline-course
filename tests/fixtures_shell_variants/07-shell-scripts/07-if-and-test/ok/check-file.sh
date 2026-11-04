#!/usr/bin/env bash
if [ -f "$1" ]; then
    echo "found $1"
else
    echo "missing $1"
fi
