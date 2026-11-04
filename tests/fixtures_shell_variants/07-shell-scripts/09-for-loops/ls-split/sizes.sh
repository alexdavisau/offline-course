#!/usr/bin/env bash
for f in $(ls logs/*.log); do
    n=$(wc -l < "$f")
    echo "$f: $n lines"
done
