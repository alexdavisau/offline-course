#!/bin/sh
# The app's executable: starts the local app on the bundled lessons and opens the browser.
here="$(cd "$(dirname "$0")" && pwd)"
# The lessons are found at ../Resources/modules without --modules.
exec "$here/trainer" local --open
