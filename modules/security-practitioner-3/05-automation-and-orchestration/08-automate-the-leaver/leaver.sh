#!/usr/bin/env bash
# leaver.sh: finds the accounts of people who have left, for tonight's
# directory sync to switch off.
# Usage: bash leaver.sh HR_EXPORT ACCOUNTS [--apply]
# Prints the accounts, sorted, one per line. Changes nothing unless the
# third argument is --apply: then it also writes them to disabled.txt.
# Refuses, with exit code 2, when more than 5 accounts would go.
set -euo pipefail
