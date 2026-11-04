#!/usr/bin/env bash
for f in logs/*.log; do
    wc -l "$f"
done
