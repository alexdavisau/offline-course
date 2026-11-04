#!/usr/bin/env bash
# backup.sh: archives a folder into backups/, named with today's date.
# Usage: bash backup.sh FOLDER
set -euo pipefail

if [ "$#" = 0 ] || [ ! -d "$1" ]; then
    echo "backup.sh: give the name of a folder to back up" >&2
    exit 1
fi
today=$(date +%Y-%m-%d)
archive="backups/backup-$today.tar.gz"
tar -czf "$archive" "$1"
echo "$archive"
echo "$today $1" >> backups/backup.log
