# Checks one goal of the attack-surface-review project, named by the first
# argument: eol, unmanaged, unapproved or count.
#
# Every goal runs review.sh with bash, twice, each time in a fresh copy of
# the work folder with any result files removed first: run A on the
# starter's inventory.csv and ports.txt, run B with check-data's in their
# place (other hosts, the same edges: a support_ends of 2026-11-02 and one of
# 2026-11-03, empty owners and managed = no, a host named after an approved
# service, a host with two unapproved ports). So typed-in lists, files made
# by hand, and a script that knows this month's hosts all fail. The working
# copy is never changed. The planted answers, and what each likely mistake
# gives instead, come from check-data/want.sh, which
# tools/fixtures/security-practitioner/gen.py writes.
# POSIX sh only (sh, dash, bash, macOS sh); BSD and GNU tools alike.
set -f
LC_ALL=C
export LC_ALL
. "$LESSON_DIR/check-data/want.sh"

fail() {
    printf '{"fail": "%s"}\n' "$(printf '%s' "$1" | tr '\n\t\r' '   ' | sed 's/\\/\\\\/g; s/"/\\"/g')"
}

# lines FILE: the file's lines, carriage returns and blanks at either end
# gone, blank lines dropped, sorted.
lines() {
    tr -d '\r' <"$1" | sed 's/[[:space:]]*$//; s/^[[:space:]]*//' | awk 'NF' | sort
}

goal=$1
case "$goal" in
eol) out=eol.txt ;;
unmanaged) out=unmanaged.txt ;;
unapproved) out=unapproved.txt ;;
count) out=count.txt ;;
*)
    fail "unknown goal $goal"
    exit 0
    ;;
esac

if [ ! -f review.sh ]; then
    fail "there's no review.sh in the work folder: press Reset to get it back"
    exit 0
fi
if [ -z "$(grep -v '^[[:space:]]*#' review.sh | grep -v '^[[:space:]]*set ' | tr -d ' \t\r\n')" ]; then
    fail "review.sh has no commands yet: write the steps in it, then press Run to try it"
    exit 0
fi
if LC_ALL=C grep -q "$(printf '\r')" review.sh; then
    fail "review.sh has Windows line endings, which bash can't read: save it with Unix (LF) line endings"
    exit 0
fi
if ! command -v bash >/dev/null 2>&1; then
    fail "couldn't find bash to run review.sh"
    exit 0
fi

TOP=$(mktemp -d "${TMPDIR:-/tmp}/surface.XXXXXX" 2>/dev/null) || {
    fail "couldn't copy the work folder"
    exit 0
}
trap 'rm -rf "$TOP"' EXIT

# run NAME: copies the work folder to $TOP/NAME, removes the result files,
# swaps in check-data's exports for run b, and runs bash review.sh there.
run() {
    mkdir "$TOP/$1" && cp -R . "$TOP/$1/work" 2>/dev/null || {
        fail "couldn't copy the work folder"
        exit 0
    }
    (
        cd "$TOP/$1/work" || exit 1
        rm -f eol.txt unmanaged.txt unapproved.txt count.txt
        if [ "$1" = b ]; then
            cp "$LESSON_DIR/check-data/inventory.csv" inventory.csv
            cp "$LESSON_DIR/check-data/ports.txt" ports.txt
        fi
        bash review.sh </dev/null >"$TOP/$1/out" 2>"$TOP/$1/err"
    )
}
run a
run b
A=$TOP/a/work
B=$TOP/b/work

# writes_out: some command in review.sh (not a comment) sends output to
# $out, with > or tee.
writes_out() {
    grep -v '^[[:space:]]*#' review.sh | grep -qE "(>|tee[^|]*)[[:space:]]*[\"']?(\./)?${out%.txt}\.txt"
}

# missing: run A wrote no $out; says why.
missing() {
    if ! writes_out; then
        if [ -f "$out" ]; then
            fail "review.sh doesn't write $out: the $out in the work folder was made some other way. Put the command that makes it in review.sh, ending > $out"
        else
            fail "review.sh doesn't write $out yet: end the step's command with > $out"
        fi
    elif [ -s "$TOP/a/err" ]; then
        fail "review.sh stopped with an error before writing $out: press Run to see it"
    else
        fail "review.sh ran, but left no $out in the work folder: write it there, ending the command with > $out"
    fi
}

# empty: run A's $out is empty; says why, an error first.
empty() {
    if [ -s "$TOP/a/err" ]; then
        fail "$out is empty, and review.sh stopped with an error: press Run to see it"
    else
        fail "$1"
    fi
}

# typed_in: run B's file is run A's answer, so the lines were typed in.
typed_in() {
    fail "with another month's exports, review.sh still writes this month's $out: work it out from the files, not typed in"
}

# whole_lines FILE: some line holds a comma or a space, so more than a host
# was printed.
whole_lines() {
    lines "$1" | grep -q '[, ]'
}

case "$goal" in
eol)
    [ -f "$A/eol.txt" ] || { missing; exit 0; }
    got=$(lines "$A/eol.txt")
    if [ "$got" = "$eol_a" ]; then
        got_b=$(lines "$B/eol.txt" 2>/dev/null)
        if [ "$got_b" = "$eol_b" ]; then
            :
        elif [ "$got_b" = "$eol_a" ]; then
            typed_in
        else
            fail "with another month's exports, eol.txt is wrong: list the hosts whose support_ends (field 3) is before \"2026-11-03\""
        fi
    elif [ "$got" = "$eol_le_a" ]; then
        fail "eol.txt lists a host whose support ends on 2026-11-03 itself: its support hasn't ended yet. Before means <, not <=, and compare with the review date \"2026-11-03\" itself, not today's date"
    elif [ -z "$got" ]; then
        empty "eol.txt is empty: compare support_ends (field 3) with \"2026-11-03\" as text, in double quotes, with -F, for the commas"
    elif printf '%s\n' "$got" | grep -qx 'host'; then
        fail "eol.txt lists the header line's host: compare the date, which leaves the header out, or skip it with NR > 1"
    elif whole_lines "$A/eol.txt"; then
        fail "eol.txt holds more than the host names: print only the host, \$1"
    else
        fail "eol.txt should list each host whose support_ends (field 3) is before 2026-11-03, compared as text: \$3 < \"2026-11-03\""
    fi
    ;;
unmanaged)
    [ -f "$A/unmanaged.txt" ] || { missing; exit 0; }
    got=$(lines "$A/unmanaged.txt")
    if [ "$got" = "$unmanaged_a" ]; then
        got_b=$(lines "$B/unmanaged.txt" 2>/dev/null)
        if [ "$got_b" = "$unmanaged_b" ]; then
            :
        elif [ "$got_b" = "$unmanaged_a" ]; then
            typed_in
        else
            fail "with another month's exports, unmanaged.txt is wrong: list each host with an empty owner (field 4) or managed (field 5) set to no"
        fi
    elif [ -n "$(printf '%s\n' "$got" | uniq -d)" ]; then
        fail "a host appears more than once in unmanaged.txt: test both with || in one awk, or pass the list through sort -u"
    elif [ "$got" = "$unmanaged_no_only_a" ]; then
        fail "unmanaged.txt is missing the hosts with no owner: an empty field equals \"\", so test \$4 == \"\" as well"
    elif [ "$got" = "$unmanaged_blank_only_a" ]; then
        fail "unmanaged.txt is missing the hosts whose managed field is no: test \$5 == \"no\" as well"
    elif [ -z "$got" ]; then
        empty "unmanaged.txt is empty: test owner (field 4) against \"\" and managed (field 5) against \"no\", with -F, for the commas"
    elif printf '%s\n' "$got" | grep -qx 'host'; then
        fail "unmanaged.txt lists the header line's host: skip it with NR > 1"
    elif whole_lines "$A/unmanaged.txt"; then
        fail "unmanaged.txt holds more than the host names: print only the host, \$1"
    else
        fail "unmanaged.txt should list each host with an empty owner (field 4) or managed (field 5) set to no"
    fi
    ;;
unapproved)
    [ -f "$A/unapproved.txt" ] || { missing; exit 0; }
    got=$(lines "$A/unapproved.txt")
    if [ "$got" = "$unapproved_a" ]; then
        got_b=$(lines "$B/unapproved.txt" 2>/dev/null)
        if [ "$got_b" = "$unapproved_b" ]; then
            :
        elif [ "$got_b" = "$unapproved_a" ]; then
            typed_in
        elif [ "$got_b" = "$unapproved_unanchored_b" ]; then
            fail "with another month's exports, unapproved.txt is missing a service on a host whose name holds an approved service's name: match the service at the end of the line, with \$"
        else
            fail "with another month's exports, unapproved.txt is wrong: list host:port for each line of ports.txt whose service isn't ssh, https, dns or smtp"
        fi
    elif [ "$got" = "$unapproved_unanchored_a" ]; then
        fail "unapproved.txt is missing a service on a host whose name holds an approved service's name (dns-01): grep -v dropped the line for the host's name. Match the service at the end of the line, with \$"
    elif [ -z "$got" ]; then
        empty "unapproved.txt is empty: keep the lines of ports.txt whose service isn't approved, with grep -v, then write each as host:port"
    elif printf '%s\n' "$got" | grep -q ' '; then
        fail "unapproved.txt has spaces in its lines: write each as host:port, a colon between them (tr can turn the space into a colon), with no service"
    elif printf '%s\n' "$got" | grep -q ':.*:'; then
        fail "unapproved.txt still has the service on its lines: write only host:port, such as with cut -d ' ' -f 1,2 before the colon goes in"
    elif printf '%s\n' "$got" | grep -qE ':(22|443|53|25|2222)$'; then
        fail "unapproved.txt lists approved services: leave out every line whose service is ssh, https, dns or smtp, with grep -v"
    else
        fail "unapproved.txt should hold host:port for each line of ports.txt whose service isn't ssh, https, dns or smtp"
    fi
    ;;
count)
    [ -f "$A/count.txt" ] || { missing; exit 0; }
    got=$(lines "$A/count.txt" | awk '{ print $1 }')
    if [ "$got" = "$count_a" ]; then
        got_b=$(lines "$B/count.txt" 2>/dev/null | awk '{ print $1 }')
        if [ "$got_b" = "$count_b" ]; then
            :
        elif [ "$(lines "$B/eol.txt" 2>/dev/null)" != "$eol_b" ] ||
            [ "$(lines "$B/unmanaged.txt" 2>/dev/null)" != "$unmanaged_b" ] ||
            [ "$(lines "$B/unapproved.txt" 2>/dev/null)" != "$unapproved_b" ]; then
            fail "with another month's exports, count.txt is wrong because eol.txt, unmanaged.txt or unapproved.txt is: get those goals passing first"
        elif [ "$got_b" = "$count_a" ]; then
            typed_in
        else
            fail "with another month's exports, count.txt is wrong: count the different hosts in the three files review.sh wrote"
        fi
    elif [ "$(lines "$A/eol.txt" 2>/dev/null)" != "$eol_a" ] ||
        [ "$(lines "$A/unmanaged.txt" 2>/dev/null)" != "$unmanaged_a" ] ||
        [ "$(lines "$A/unapproved.txt" 2>/dev/null)" != "$unapproved_a" ]; then
        fail "count.txt counts the hosts in eol.txt, unmanaged.txt and unapproved.txt, and one of those is wrong: get those goals passing first"
    elif [ "$got" = "$count_lines_a" ]; then
        fail "count.txt counts every line of the three files, but a host in two files, or with two unapproved ports, counts once: cut each line down to the host, then sort -u"
    elif [ "$got" = "$count_pairs_a" ]; then
        fail "count.txt counts host:port pairs as different hosts: cut the port off unapproved.txt's lines (cut -d : -f 1) before sort -u"
    elif [ -z "$got" ]; then
        empty "count.txt is empty: end the count's pipeline with wc -l > count.txt"
    elif ! printf '%s\n' "$got" | grep -qx '[0-9][0-9]*'; then
        fail "count.txt should hold one whole number, such as wc -l prints"
    else
        fail "count.txt should hold how many different hosts appear across eol.txt, unmanaged.txt and unapproved.txt (the host part of host:port)"
    fi
    ;;
esac
exit 0
