# cp-folder: photos-backup holds exactly copies of beach.txt and park.txt; photos is unchanged.
# The lines are written here, not read from the starter.
. "$MODULE_DIR/_lib/shellcheck.sh"

beach="Sunset at Bondi"
park="Picnic in Centennial Park"
if ! has_dir photos-backup; then
    if ! has_dir photos; then
        fail "photos has gone — cp keeps the original (mv is the one that moves it). Press Reset to get it back"
    elif has_file photos-backup; then
        fail "photos-backup is a file, not a folder: a single file was copied to that name. Press Reset, then copy the whole photos folder with cp -R"
    elif has_dir_any_case . photos-backup; then
        fail "photos-backup has different capital letters — names are case-sensitive, so use photos-backup in lower case"
    elif [ -n "$(find . -mindepth 1 -maxdepth 1 -type d ! -name photos ! -name '.*' -print | head -n 1)" ]; then
        fail "there's a new folder, but it isn't called photos-backup — check the spelling of the new name. Press Reset to start again"
    else
        fail "there's no photos-backup folder yet — cp copies a folder only with -R"
    fi
    exit 0
fi
if has_dir photos-backup/photos; then
    fail "the copy went inside photos-backup, as photos-backup/photos — the folder already existed when you copied. Press Reset and copy once"
    exit 0
fi
for n in beach.txt park.txt; do
    if [ $n = beach.txt ]; then want=$beach; else want=$park; fi
    if ! has_file photos-backup/$n; then
        fail "photos-backup has no $n"
    elif ! holds photos-backup/$n "$want"; then
        fail "$n in photos-backup doesn't hold the same text as the original — copy it with cp -R. Press Reset to start again"
    fi
done
n=$(stray_count photos-backup "beach.txt park.txt")
if [ "$n" -gt 0 ]; then
    fail "photos-backup holds more than copies of the two photos files — press Reset and copy once"
fi
if ! has_dir photos; then
    fail "photos has gone — cp keeps the original. Press Reset to get it back"
elif ! holds photos/beach.txt "$beach" || ! holds photos/park.txt "$park"; then
    fail "photos has changed — it should still hold beach.txt and park.txt as they started. Press Reset to start again"
fi
exit 0
