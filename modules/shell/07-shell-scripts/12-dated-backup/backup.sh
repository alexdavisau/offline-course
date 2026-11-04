#!/usr/bin/env bash
# backup.sh: archives a folder into backups/, named with today's date.
# Usage: bash backup.sh FOLDER
#
# 1. Stop at the first error.
# 2. With no folder, or a name that isn't a folder: say so on standard error, exit 1.
# 3. Work out today's date as YYYY-MM-DD.
# 4. Archive the folder as backups/backup-DATE.tar.gz and print the archive's path.
# 5. Add a line DATE FOLDER to backups/backup.log.
