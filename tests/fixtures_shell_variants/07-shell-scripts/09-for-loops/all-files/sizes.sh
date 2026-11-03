#!/usr/bin/env bash
for f in logs/*; do
    n=$(wc -l < "$f")
    echo "$f: $n lines"
done
