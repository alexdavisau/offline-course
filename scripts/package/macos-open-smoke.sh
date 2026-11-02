#!/usr/bin/env bash
# macOS CI only: copy the .app out of the dmg, start it with `open` (as a double-click does), wait
# for the local app's /healthz on 4747, then stop it with Quit app. Fails on a refused launch.
# Usage: scripts/package/macos-open-smoke.sh [dmg]
set -euo pipefail
dmg="${1:-$(ls dist/*/trainer-*-macos-universal.dmg)}"
work="$(mktemp -d)"
mnt="$work/mnt"; mkdir -p "$mnt"
hdiutil attach "$dmg" -mountpoint "$mnt" -nobrowse -readonly
cp -R "$mnt/Offline Course.app" "$work/"
hdiutil detach "$mnt"
app="$work/Offline Course.app"
codesign --verify --deep --strict "$app"
# Something already answering on 4747 would make this pass without the app.
if curl -s -o /dev/null --max-time 2 http://127.0.0.1:4747/; then
  echo "port 4747 is already in use before the launch" >&2; exit 1
fi
open "$app"
log="$HOME/Library/Logs/Offline Course/trainer.log"
for _ in $(seq 1 60); do
  body="$(curl -fs --max-time 2 http://127.0.0.1:4747/healthz || true)"
  if [[ "$body" == *'"app":"trainer"'* ]]; then
    echo "the app answered on 4747"
    curl -fsS -X POST -H 'Origin: http://127.0.0.1:4747' http://127.0.0.1:4747/api/local/quit >/dev/null || true
    exit 0
  fi
  sleep 1
done
echo "the app did not answer on 4747 within 60 s" >&2
tail -20 "$log" 2>/dev/null >&2 || true
exit 1
