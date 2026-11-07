#!/usr/bin/env bash
# night.sh: who attacked the tracking site on the night of 31 October?
# Run it in the work folder with: bash night.sh
# It reads access.log and auth.log, and writes five files:
#   attackers.txt      each address that sent an injection or traversal attempt
#   traversal.txt      how many requests were traversal attempts
#   sprayer.txt        the address that failed against the most different accounts
#   first-success.txt  the timestamp of that address's first successful sign-in
#   ua.txt             (stretch) the user agent of the address with the most requests
set -euo pipefail
