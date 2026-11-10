#!/usr/bin/env bash
# spray.sh: who sprayed passwords, and which account was brute-forced.
# Run it in the work folder with: bash spray.sh
# It reads auth.log and writes two files:
#   sprayer.txt      the address that failed against the most different accounts
#   bruteforced.txt  the account with the most failures from one address
set -euo pipefail

# The address is the last field and the account two before it, on known and
# unknown accounts' lines alike. sort -u keeps each address and account pair
# once, so uniq -c then counts different accounts, not failures.
grep ' failed ' auth.log | awk '{ print $NF, $(NF-2) }' | sort -u | cut -d ' ' -f 1 | sort | uniq -c | sort -rn | head -n 1 | awk '{ print $2 }' > sprayer.txt

# Every failure counts here: the pair seen most often.
grep ' failed ' auth.log | awk '{ print $NF, $(NF-2) }' | sort | uniq -c | sort -rn | head -n 1 | awk '{ print $3 }' > bruteforced.txt
