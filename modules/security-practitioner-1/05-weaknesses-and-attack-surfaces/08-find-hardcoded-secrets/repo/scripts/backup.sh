#!/bin/sh
# Nightly database backup.
# Never paste an lsk_live_ key here: the backup job reads it from the vault.
set -eu
lskdb-dump --out "/backups/tracking-$(date +%Y-%m-%d).sql"
