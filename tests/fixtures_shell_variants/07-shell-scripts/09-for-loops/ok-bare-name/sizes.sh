#!/usr/bin/env bash
for f in logs/*.log; do
    echo "${f#logs/}: $(wc -l < "$f") lines"
done
