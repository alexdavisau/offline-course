#!/usr/bin/env bash
for f in logs/*.log; do
    n=$(wc -l < "$f")
    echo "$f:       $n lines"
done
