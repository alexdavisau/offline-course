# xargs: no .tmp file is left under build/, and every other file is untouched.
# The other files' lines are written here, never read from the starter.
. "$MODULE_DIR/_lib/shellcheck.sh"

if ! has_dir build; then
    fail "the build folder has gone — press Reset and delete only the .tmp files"
    exit 0
fi
left=$(find build -name '*.tmp' 2>/dev/null)
if [ -n "$left" ]; then
    if [ -z "$(find build -maxdepth 1 -name '*.tmp')" ]; then
        fail "the .tmp files inside build/cache are still there — find searches every folder below build, so let find make the list"
    else
        fail "there are still .tmp files under build — pipe find's list into xargs rm"
    fi
fi
holds build/app.js "console.log('tracker');" || fail "build/app.js has gone or changed — press Reset and delete only the .tmp files"
holds build/index.html "<h1>Tracker</h1>" || fail "build/index.html has gone or changed — press Reset and delete only the .tmp files"
holds build/cache/README.txt "Cache for the tracker build." || fail "build/cache/README.txt has gone or changed — press Reset and delete only the .tmp files"
exit 0
