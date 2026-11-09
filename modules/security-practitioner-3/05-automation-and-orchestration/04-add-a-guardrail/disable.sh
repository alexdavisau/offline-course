#!/usr/bin/env bash
# disable.sh: queues the accounts in leavers.txt for tonight's
# directory sync, which switches off every account in disabled.txt.
# Run it in the work folder with: bash disable.sh
set -euo pipefail
cat leavers.txt > disabled.txt
echo "queued for tonight's sync:"
cat disabled.txt
