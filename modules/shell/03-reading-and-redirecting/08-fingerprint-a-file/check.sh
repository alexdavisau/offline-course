# fingerprint-a-file: hashes.txt holds the SHA-256 of both firmware files, each
# on a line with the file's name. The hashes are worked out here from the working
# copy's files (the one exception to "literals only": a hash is a fact of the bytes).
. "$MODULE_DIR/_lib/shellcheck.sh"

f=hashes.txt
if ! has_file "$f"; then
    fail "there's no hashes.txt in the work folder yet — save the hash tool's output with > hashes.txt"
    exit 0
fi
if is_blank "$f"; then
    fail "hashes.txt is empty — save the hash tool's output in it"
    exit 0
fi
# A first word of exactly 40 hex characters is SHA-1 (shasum without -a 256).
if tr -d '\r' <"$f" | awk 'length($1) == 40 && $1 ~ /^[0-9a-f]+$/ { found = 1 } END { exit !found }'; then
    fail "those hashes are 40 characters long: that's SHA-1, not SHA-256. Add -a 256 to shasum"
    exit 0
fi
for n in scanner-fw-2.3.txt scanner-fw-2.4.txt; do
    if ! has_file "downloads/$n"; then
        fail "downloads/$n has gone — press Reset to get it back"
        continue
    fi
    h=$(sha256_of "downloads/$n")
    if ! grep -F -e "$h" "$f" | grep -qF -e "$n"; then
        if grep -qF -e "$n" "$f"; then
            fail "hashes.txt names $n, but not with its SHA-256 — hash the file in downloads, not published.txt"
        else
            fail "hashes.txt has no line for $n yet"
        fi
    fi
done
exit 0
