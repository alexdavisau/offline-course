# pipe: photo-count.txt starts with the number of photos in photos/dock (23).
. "$MODULE_DIR/_lib/shellcheck.sh"

f=photo-count.txt
if ! has_file "$f"; then
    fail "there's no photo-count.txt in the work folder yet — save the count with > at the end of the line"
    exit 0
fi
n=$(first_number "$f")
if [ "$n" = 23 ]; then
    exit 0
elif [ -z "$n" ]; then
    fail "photo-count.txt holds no number — pipe ls into wc -l and save what it prints"
elif [ "$n" = 24 ]; then
    fail "24 is one too many: the extra line is ls -l's total line. Use plain ls"
elif [ "$n" = 1 ]; then
    fail "that counts one thing, not the photos — list photos/dock with ls, then pipe it into wc -l"
else
    fail "photo-count.txt's number isn't the number of photos in photos/dock — list the folder with ls and count the lines"
fi
exit 0
