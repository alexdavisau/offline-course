#!/usr/bin/env bash
# sizes.sh: prints how many lines each depot's log in logs/ has.
for f in logs/*.log; do
    n=$(wc -l < "$f")
    echo "$f: $n lines"
done
