#!/usr/bin/env bash
# review.sh: Larkspur's attack-surface review.
# Run it in the work folder with: bash review.sh
# It reads inventory.csv and ports.txt, and writes four files:
#   eol.txt         hosts whose support ended before 2026-11-03
#   unmanaged.txt   hosts with no owner, or with managed set to no
#   unapproved.txt  host:port for each service that isn't approved
#   count.txt       (stretch) how many different hosts the three list
set -euo pipefail

