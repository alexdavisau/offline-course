# Tests for shellcheck.sh. POSIX sh; run as: sh modules/shell/_lib/test_shellcheck.sh
# tests/shellcheck_helper.rs runs it under sh (and bash and dash when present).
# Prints one line per failed test and exits non-zero if any failed.

here=$(cd "$(dirname "$0")" && pwd)
. "$here/shellcheck.sh"

bad=0
t() { # NAME GOT WANT
    if [ "$2" != "$3" ]; then
        printf 'FAIL %s\n  got:  [%s]\n  want: [%s]\n' "$1" "$2" "$3"
        bad=$((bad + 1))
    fi
}
yes_() { if "$@"; then echo yes; else echo no; fi; }

tmp=$(mktemp -d 2>/dev/null || mktemp -d -t shellcheck)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp" || exit 1

# fail: one well-formed JSON line, escaped.
t "fail plain" "$(fail 'no folder called trip yet')" '{"fail": "no folder called trip yet"}'
t "fail quote" "$(fail 'say "hi"')" '{"fail": "say \"hi\""}'
t "fail backslash" "$(fail 'a\b')" '{"fail": "a\\b"}'
t "fail newline tab" "$(fail "$(printf 'one\ntwo\tthree')")" '{"fail": "one two three"}'
t "fail control" "$(fail "$(printf 'a\033[1mb\rc')")" '{"fail": "a[1mb c"}'
t "fail one line" "$(fail "$(printf 'x\ny\n')" | wc -l | tr -d ' ')" "1"

# has_dir / has_file: case-exact at every step, even on a case-insensitive disk.
mkdir -p trip/maps Recipes
: > trip/maps/route.txt
: > Notes.txt
t "has_dir top" "$(yes_ has_dir trip)" yes
t "has_dir nested" "$(yes_ has_dir trip/maps)" yes
t "has_dir file is not dir" "$(yes_ has_dir trip/maps/route.txt)" no
t "has_file nested" "$(yes_ has_file trip/maps/route.txt)" yes
t "has_file dir is not file" "$(yes_ has_file trip/maps)" no
t "has_dir wrong case top" "$(yes_ has_dir recipes)" no
t "has_dir wrong case middle" "$(yes_ has_file TRIP/maps/route.txt)" no
t "has_file wrong case" "$(yes_ has_file notes.txt)" no
t "has_dir missing" "$(yes_ has_dir nothing/here)" no
t "has_any_case" "$(yes_ has_any_case . recipes)" yes
t "has_any_case none" "$(yes_ has_any_case . soups)" no
t "has_dir_any_case folder" "$(yes_ has_dir_any_case . recipes)" yes
t "has_dir_any_case file" "$(yes_ has_dir_any_case . notes.txt)" no
t "has_dir_any_case none" "$(yes_ has_dir_any_case . soups)" no

# is_blank
: > empty.txt
printf '\n  \n\t\n' > spaces.txt
printf 'x' > full.txt
t "blank empty" "$(yes_ is_blank empty.txt)" yes
t "blank spaces" "$(yes_ is_blank spaces.txt)" yes
t "blank full" "$(yes_ is_blank full.txt)" no

# norm: trailing spaces, CRs and trailing blank lines go; no final newline is fine.
printf 'one  \r\ntwo\n\n\n' > a.txt
printf 'one\ntwo' > b.txt
t "norm trailing" "$(norm a.txt)" "$(printf 'one\ntwo')"
t "norm no newline" "$(norm b.txt)" "$(printf 'one\ntwo')"
t "norm lines" "$(norm a.txt | wc -l | tr -d ' ')" "2"

# names_in: plain, columns, -F and -m marks, colours, long listings, -a, folder prefixes.
want=$(printf 'flour.txt\nsalt.txt\nsugar.txt')
printf 'flour.txt\nsalt.txt\nsugar.txt\n' > l1
t "names plain" "$(names_in l1)" "$want"
printf 'sugar.txt  flour.txt\tsalt.txt\n' > l2
t "names columns" "$(names_in l2)" "$want"
printf '\033[1;34mflour.txt\033[0m\nsalt.txt\nsugar.txt\n' > l4
t "names colour" "$(names_in l4)" "$want"
printf 'total 0\n-rw-r--r--  1 sam  staff  0 Oct 18 02:06 flour.txt\n-rw-r--r--@ 1 sam  staff  0 Oct 18 02:06 salt.txt\n-rw-r--r--+ 1 sam staff 0 Oct 18 2025 sugar.txt\n' > l5
t "names long bsd" "$(names_in l5)" "$want"
printf 'total 8\ndrwxr-xr-x 2 sam sam 4096 Oct 18 02:06 .\ndrwxr-xr-x 3 sam sam 4096 Oct 18 02:06 ..\n-rw-r--r-- 1 sam sam 0 Oct 18 02:06 flour.txt\n-rw-r--r-- 1 sam sam 0 Oct 18 02:06 salt.txt\n-rw-r--r-- 1 sam sam 0 Oct 18 02:06 sugar.txt\n' > l7
t "names long -a gnu" "$(names_in l7)" "$want"
printf './\n../\n.keep\nmaps/\nnotes.txt\npacking/\n' > l8
t "names -aF" "$(names_in l8)" "$(printf 'maps\nnotes.txt\npacking')"
printf 'maps@\nrun*\npipe|\nsock=\n\n\n' > l9
t "names marks" "$(names_in l9)" "$(printf 'maps\npipe\nrun\nsock')"
printf 'flour.txt, salt.txt, sugar.txt\n' > l13
t "names commas (ls -m)" "$(names_in l13)" "$want"
printf 'pantry/flour.txt\npantry/salt.txt\n./pantry/sugar.txt\n' > l14
t "names folder in front (ls pantry/*)" "$(names_in l14)" "$want"
printf '*\n' > l15
t "names star is not globbed" "$(names_in l15)" ""
t "names dupes once" "$(printf 'a\na\nb\n' > l10; names_in l10)" "$(printf 'a\nb')"
t "names_count" "$(names_count l8)" "3"
: > l11
t "names empty" "$(names_in l11)" ""

# same_names, missing_names, extra_count
t "same yes" "$(yes_ same_names l5 'sugar.txt flour.txt salt.txt')" yes
t "same no" "$(yes_ same_names l5 'flour.txt salt.txt')" no
t "missing" "$(missing_names l1 'flour.txt pepper.txt salt.txt rice.txt')" "pepper.txt rice.txt"
t "extra" "$(extra_count l1 'flour.txt')" "2"
t "extra none" "$(extra_count l1 'flour.txt salt.txt sugar.txt')" "0"

# path_line / ends_with: one non-blank line starting with /.
printf '/home/sam/work/orchard/apples\n' > p1
printf '/home/sam/work/orchard/apples/  \n\n' > p2
printf 'orchard/apples\n' > p3
printf '/a/orchard/apples\n/b\n' > p4
printf '/home/sam/work/big-orchard/apples\n' > p5
t "path_line" "$(path_line p2)" "/home/sam/work/orchard/apples"
t "line_count" "$(line_count p4)" "2"
t "ends plain" "$(yes_ ends_with p1 orchard/apples)" yes
t "ends slash" "$(yes_ ends_with p2 orchard/apples)" yes
t "ends relative" "$(yes_ ends_with p3 orchard/apples)" no
t "ends two lines" "$(yes_ ends_with p4 orchard/apples)" no
t "ends partial name" "$(yes_ ends_with p5 orchard/apples)" no
t "ends case" "$(yes_ ends_with_any_case p1 Orchard/APPLES)" yes
t "ends case exact" "$(yes_ ends_with p1 Orchard/APPLES)" no

# stray_count: exact names, dotfiles ignored, empty folder is 0.
mkdir -p s1/Maps s2
: > s1/notes.txt
: > s1/.DS_Store
: > "s1/odd name"
t "stray none" "$(stray_count s1 'Maps notes.txt odd')" "1"
t "stray case" "$(stray_count s1 'maps notes.txt')" "2"
t "stray empty" "$(stray_count s2 'x')" "0"
mkdir -p s3
: > "s3/two
lines"
: > s3/keep
t "stray newline name" "$(stray_count s3 'keep')" "1"

# holds: one exact line, final newline optional; case-exact path.
mkdir -p h1
printf 'tax return\n' > h1/tax.pdf
printf 'tax return' > h1/bare.pdf
printf 'tax return\n\n' > h1/two.pdf
printf 'tax return \n' > h1/space.pdf
: > h1/empty.pdf
t "holds newline" "$(yes_ holds h1/tax.pdf 'tax return')" yes
t "holds no newline" "$(yes_ holds h1/bare.pdf 'tax return')" yes
t "holds extra blank line" "$(yes_ holds h1/two.pdf 'tax return')" no
t "holds extra space" "$(yes_ holds h1/space.pdf 'tax return')" no
t "holds empty" "$(yes_ holds h1/empty.pdf 'tax return')" no
t "holds other text" "$(yes_ holds h1/tax.pdf 'rates notice')" no
t "holds missing" "$(yes_ holds h1/none.pdf 'tax return')" no
t "holds wrong case" "$(yes_ holds h1/TAX.pdf 'tax return')" no
t "holds folder" "$(yes_ holds h1 'tax return')" no

# first_number: wc and uniq -c padding, a name after it, CRs, nothing.
printf '30 logs/access.log\n' > n1
printf '      30 logs/access.log\r\n' > n2
printf 'lines: 7\n12\n' > n3
printf 'none here\n' > n4
: > n5
t "first_number gnu" "$(first_number n1)" "30"
t "first_number bsd" "$(first_number n2)" "30"
t "first_number words first" "$(first_number n3)" "7"
t "first_number none" "$(first_number n4)" ""
t "first_number empty" "$(first_number n5)" ""

# count_pairs: GNU (7 wide) and BSD (4 wide) padding read the same.
printf '     21 200\n      5 404\n\n' > c1
printf '  21 200\r\n   5 404\n' > c2
t "count_pairs gnu" "$(count_pairs c1)" "$(printf '21 200\n5 404')"
t "count_pairs bsd" "$(count_pairs c2)" "$(printf '21 200\n5 404')"

# path_set: ./ and trailing / dropped, spaces in names kept, sorted, each once.
printf './share/b.csv\nshare/a.csv\nshare/a.csv\n\nshare/ops/\n' > ps1
t "path_set" "$(path_set ps1)" "$(printf 'share/a.csv\nshare/b.csv\nshare/ops')"
printf 'Project Notes/old draft.bak  \r\n./Project Notes/a.bak\n' > ps2
t "path_set spaces" "$(path_set ps2)" "$(printf 'Project Notes/a.bak\nProject Notes/old draft.bak')"
printf '*\n' > ps3
printf 'share/\nshare//ops\nshare//ops/rosters/\n' > ps4
t "path_set bsd double slash" "$(path_set ps4)" "$(printf 'share\nshare/ops\nshare/ops/rosters')"
t "path_set star is not globbed" "$(path_set ps3)" "*"

# sha256_of: the hash only, whichever tool is found.
printf 'abc' > sh1
t "sha256_of" "$(sha256_of sh1)" "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"

# perm_of: the mode only, for files and folders; nothing for a missing path.
mkdir -p pm/dir
: > pm/a
: > "pm/b c"
chmod 640 pm/a
chmod 755 "pm/b c"
chmod 750 pm/dir
t "perm_of file" "$(perm_of pm/a)" "-rw-r-----"
t "perm_of space" "$(perm_of "pm/b c")" "-rwxr-xr-x"
t "perm_of folder" "$(perm_of pm/dir)" "drwxr-x---"
t "perm_of missing" "$(perm_of pm/none)" ""

# looks_like_drvfs: every file 777, at least one; folders don't count.
mkdir -p dv1/sub dv2 dv3 dv4
: > dv1/a
: > dv1/sub/b
chmod 777 dv1/a dv1/sub/b
: > dv2/a
: > dv2/b
chmod 777 dv2/a
chmod 644 dv2/b
: > dv4/a
chmod 666 dv4/a
t "drvfs all 777" "$(yes_ looks_like_drvfs dv1)" yes
t "drvfs one not" "$(yes_ looks_like_drvfs dv2)" no
t "drvfs empty" "$(yes_ looks_like_drvfs dv3)" no
t "drvfs 666" "$(yes_ looks_like_drvfs dv4)" no

# squeezed: padding inside and before a line made single, blank lines kept.
printf 'orders.txt has       12 lines\r\n\n  a\tb  \n\n' > sq1
t "squeezed" "$(squeezed sq1)" "$(printf 'orders.txt has 12 lines\n\na b')"

# script_ready: missing, blank, CRLF and fine.
printf '#!/usr/bin/env bash\r\necho hi\r\n' > crlf.sh
printf '  \n' > blank.sh
printf '#!/usr/bin/env bash\necho hi\n' > ok.sh
t "script_ready missing" "$(script_ready none.sh)" '{"fail": "there'"'"'s no none.sh in the work folder — press Reset to get it back"}'
t "script_ready missing status" "$(script_ready none.sh >/dev/null; echo "$?")" 1
t "script_ready blank" "$(script_ready blank.sh | grep -c empty)" 1
t "script_ready crlf" "$(script_ready crlf.sh | grep -c 'line endings')" 1
t "script_ready ok" "$(script_ready ok.sh; echo "$?")" 0

# is_gzip and tar_names: compressed or not; ./ prefixes, folders and ._ files dropped.
mkdir -p tn/box "tn/Q3 box"
printf 'a\n' > tn/box/a.txt
printf 'b\n' > tn/box/b.txt
printf 'c\n' > "tn/Q3 box/c d.txt"
printf 'x\n' > tn/box/._a.txt
(cd tn && tar -czf ../tn1.tar.gz box && tar -cf ../tn2.tar box && tar -czf ../tn3.tar.gz . && tar -czf ../tn4.tar.gz "Q3 box")
t "is_gzip yes" "$(yes_ is_gzip tn1.tar.gz)" yes
t "is_gzip no" "$(yes_ is_gzip tn2.tar)" no
t "is_gzip missing" "$(yes_ is_gzip none.tar.gz)" no
t "tar_names" "$(tar_names tn1.tar.gz)" "$(printf 'box/a.txt\nbox/b.txt')"
t "tar_names dot" "$(tar_names tn3.tar.gz | grep -c '^box/')" 2
t "tar_names dot prefix" "$(tar_names tn3.tar.gz | grep -c '^\./')" 0
t "tar_names space" "$(tar_names tn4.tar.gz)" "Q3 box/c d.txt"
t "tar_names unreadable" "$(tar_names sq1)" ""

# run_copy: a copy, swaps, the date shim, exit code and streams; the working
# copy is untouched. In a subshell, since run_copy sets its own EXIT trap.
mkdir rc && cd rc || exit 1
printf 'one\n' > data.txt
printf '#!/usr/bin/env bash\necho "$# $1"\ncat data.txt\ndate +%%Y-%%m-%%d\necho oops >&2\necho changed > data.txt\nexit 3\n' > s.sh
got=$(
    RUN_SWAP='printf "two\n" > data.txt'
    RUN_DATE=2031-02-14
    run_copy s.sh 'a b'
    printf '%s|' "$RUN_CODE" "$(cat "$RUN_OUT")" "$(cat "$RUN_ERR")" "$(cat "$RUN_DIR/../code")" "$(cat "$RUN_DIR/data.txt")"
    RUN_SWAP=
    RUN_DATE=
    run_copy s.sh
    printf '%s|' "$(sed -n 3p "$RUN_OUT" | grep -c 2031-02-14)"
    printf 'more\n' >> "$RUN_DIR/data.txt"
    run_again s.sh x
    printf '%s|%s' "$(sed -n 2p "$RUN_OUT")" "$_RUN_TOP"
)
top=${got##*|}
got=${got%|*}
t "run_copy" "$got" "$(printf '3|1 a b\ntwo\n2031-02-14|oops|3|changed|0|changed')"
t "run_copy cleans up" "$(yes_ test -d "$top")" no
t "run_copy leaves the work alone" "$(cat data.txt)" one
t "run_copy before" "$(RUN_SWAP='rm data.txt'; run_copy s.sh; cat "$RUN_BEFORE")" "./s.sh"
# A copy that can't be made: one fail line, and the check ends.
t "run_copy broken" "$(TMPDIR=$tmp/none run_copy s.sh; echo after)" '{"fail": "couldn'"'"'t copy the work folder"}'
# Stale copies a day old are swept; fresh ones are kept.
mkdir -p "$tmp/sw/runcopy.old" "$tmp/sw/runcopy.new"
touch -t 202401010000 "$tmp/sw/runcopy.old"
(TMPDIR=$tmp/sw run_copy s.sh) >/dev/null
t "run_copy sweeps old" "$(yes_ test -d "$tmp/sw/runcopy.old")" no
t "run_copy keeps new" "$(yes_ test -d "$tmp/sw/runcopy.new")" yes
cd .. || exit 1

if [ "$bad" -eq 0 ]; then echo "ok: shellcheck.sh"; else echo "$bad failed"; exit 1; fi
