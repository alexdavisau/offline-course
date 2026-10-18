# remove-a-folder: old-photos is gone; photos/c.txt is unchanged.
# The line is written here, not read from the starter.
. "$MODULE_DIR/_lib/shellcheck.sh"

best="Best photo of the trip"
if ! has_dir photos; then
    fail "photos was removed too, and rm has no undo. Press Reset to get it back (only the course can do that)"
elif ! has_file photos/c.txt; then
    fail "photos/c.txt has gone, and rm has no undo. Press Reset to get it back"
elif ! holds photos/c.txt "$best"; then
    fail "photos/c.txt has changed — press Reset to start again"
fi
if has_dir old-photos; then
    n=$(stray_count old-photos "")
    if [ "$n" -eq 0 ]; then
        fail "old-photos is empty but still there: rmdir or rm -r removes the folder"
    elif has_file old-photos/a.txt && has_file old-photos/b.txt; then
        fail "old-photos is still there — rmdir removes only an empty folder; rm -r removes a folder and everything in it"
    else
        fail "old-photos still holds a file — remove the folder and everything in it"
    fi
elif has_any_case . old-photos; then
    fail "old-photos is still there — remove it with rmdir or rm -r"
fi
exit 0
