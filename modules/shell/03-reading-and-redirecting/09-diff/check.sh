# diff: changes.txt holds diff's output for the two sshd_config files: both
# changed settings, from each side. Normal (<, >) and unified (-, +) forms pass,
# in either argument order; diff -u's ---, +++ and @@ header lines are ignored.
. "$MODULE_DIR/_lib/shellcheck.sh"

f=changes.txt
if ! has_file "$f"; then
    fail "there's no changes.txt in the work folder yet — save diff's output with > changes.txt"
    exit 0
fi
if is_blank "$f"; then
    fail "changes.txt is empty: diff prints nothing when the two files are the same. Compare the baseline with config/sshd_config"
    exit 0
fi
# The marked lines, without their marker: "< X", "> X", "-X" and "+X" become X.
marked=$(tr -d '\r' <"$f" | grep -v -e '^---' -e '^+++' -e '^@@' | sed -n 's/^[<>] //p; s/^[-+]//p' | sed 's/[[:space:]]*$//')
has() { printf '%s\n' "$marked" | grep -qxF -e "$1"; }
missing=0
for s in "PermitRootLogin no" "PermitRootLogin yes" "PasswordAuthentication no" "PasswordAuthentication yes"; do
    has "$s" || missing=$((missing + 1))
done
if [ "$missing" -eq 0 ]; then
    if has "Port 22" || has "UsePAM yes"; then
        fail "changes.txt marks settings that are the same in both files — save only diff's output"
    fi
elif grep -q 'PermitRootLogin yes' "$f" && ! grep -q 'PermitRootLogin no' "$f"; then
    fail "changes.txt holds only one side of each change — diff the baseline and the current file, naming both"
else
    fail "changes.txt doesn't show both changed settings from each file — save the output of diff with the two files"
fi
exit 0
