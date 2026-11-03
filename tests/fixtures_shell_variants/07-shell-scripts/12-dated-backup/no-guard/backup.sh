#!/usr/bin/env bash
set -euo pipefail
today=$(date +%Y-%m-%d)
archive="backups/backup-$today.tar.gz"
tar -czf "$archive" "$1"
echo "$archive"
echo "$today $1" >> backups/backup.log
