#!/usr/bin/env bash
if [ -d "$1" ]; then
    echo "found $1"
else
    echo "missing $1"
fi
