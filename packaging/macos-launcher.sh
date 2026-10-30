#!/bin/sh
# The app's executable: starts the local app on the bundled lessons, opens the browser, and exits.
# trainer carries on in the background, so macOS doesn't count the app as running: opening it
# again runs this script again, and the second trainer finds the first on its port, opens the
# browser on it and exits. "Quit app" in the page stops it (nothing here answers the Dock's Quit).
here="$(cd "$(dirname "$0")" && pwd)"
logs="$HOME/Library/Logs/Offline Course"
mkdir -p "$logs"
# The lessons are found at ../Resources/modules without --modules.
nohup "$here/trainer" local --open >>"$logs/trainer.log" 2>&1 </dev/null &
pid=$!
# A start that fails at once (another program has the port) would otherwise show nothing.
sleep 3
if ! kill -0 "$pid" 2>/dev/null && ! wait "$pid"; then
  osascript -e 'display alert "Offline Course could not start" message "The reason is in ~/Library/Logs/Offline Course/trainer.log."' >/dev/null 2>&1
fi
exit 0
