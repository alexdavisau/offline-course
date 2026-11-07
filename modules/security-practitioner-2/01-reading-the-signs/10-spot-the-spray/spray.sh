#!/usr/bin/env bash
# spray.sh: who sprayed passwords, and which account was brute-forced.
# Run it in the work folder with: bash spray.sh
# It reads auth.log and writes two files:
#   sprayer.txt      the address that failed against the most different accounts
#   bruteforced.txt  the account with the most failures from one address
set -euo pipefail
