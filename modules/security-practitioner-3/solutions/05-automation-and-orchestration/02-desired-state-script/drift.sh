#!/usr/bin/env bash
# drift.sh: reports the settings that have drifted from the baseline.
# Usage: bash drift.sh BASELINE CURRENT
# Both files hold one name=value line per setting, the same settings,
# in any order. Prints each drifted setting's line from CURRENT, one
# per line, in sorted order. Exits 1 if any drifted, 0 if none did.
set -euo pipefail
drift=$(diff <(sort "$1") <(sort "$2") | grep '^>' | sed 's/^> //' || true)
if [ -n "$drift" ]; then
    echo "$drift"
    exit 1
fi
exit 0
