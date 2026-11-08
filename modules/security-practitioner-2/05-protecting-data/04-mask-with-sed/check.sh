# mask-with-sed: mask.txt holds one sed -E command that masks each phone
# number in a customer list (a whole field of ten digits starting with 0,
# with or without single spaces) as seven stars and its last three digits,
# spaces dropped, and changes nothing else; customers-masked.csv is
# customers.csv run through it.
#
# The command is run with sed -E on probe rows, one at a time (a mobile with
# and without spaces, a landline with and without, an empty phone, Darwin's
# postcode 0800 beside an empty phone, a quoted name holding a comma, the
# phone in the second column, and an eight-digit old account number starting
# with 0 before the phone), then on another customer list the learner never
# sees (check-data/customers.csv, columns in another order, with the account
# number) and on the
# starter's. So a command that only fits this file, such as one that counts
# commas to find the phone or lists this file's numbers, fails. Each wrong
# probe says which field went wrong and how. customers-masked.csv is then
# compared with the right file. The probes and right files come from
# check-data/, which tools/fixtures/security-practitioner/gen.py writes.
# POSIX sh only (sh, dash, bash, macOS sh); BSD and GNU sed alike.
set -f
LC_ALL=C
export LC_ALL
. "$LESSON_DIR/check-data/want.sh"

fail() {
    printf '{"fail": "%s"}\n' "$(printf '%s' "$1" | tr '\n\t\r' '   ' | tr -d '\000-\037\177' | sed 's/\\/\\\\/g; s/"/\\"/g')"
}

# norm FILE: carriage returns and blanks at line ends gone, blank lines
# dropped.
norm() {
    tr -d '\r' <"$1" | sed 's/[[:space:]]*$//' | awk 'NF'
}

TOP=$(mktemp -d "${TMPDIR:-/tmp}/mask.XXXXXX" 2>/dev/null) || {
    fail "couldn't make a folder to try your command in"
    exit 0
}
trap 'rm -rf "$TOP"' EXIT

# run FILE: FILE through the learner's command, in a folder of its own so a
# w command can't write into the work folder. Its status is sed's.
run() {
    (cd "$TOP" && sed -E -e "$cmd" "$1" 2>/dev/null)
}

# apply LINE: one line through the learner's command.
apply() {
    printf '%s\n' "$1" >"$TOP/line"
    run "$TOP/line"
}

# diag WANT GOT NAMES ORIG: the first field where GOT differs from WANT, as
# name, want, got and the probe's own value, joined by tabs; or "commas"
# when GOT has another number of commas.
diag() {
    printf '%s\n%s\n%s\n%s\n' "$3" "$1" "$2" "$4" | awk -F, '
        NR == 1 { split($0, names, " ") }
        NR == 2 { w = split($0, want, ",") }
        NR == 3 { g = split($0, got, ",") }
        NR == 4 {
            split($0, orig, ",")
            if (g != w) { print "commas"; exit }
            for (i = 1; i <= w; i++)
                if (want[i] != got[i]) { print names[i] "\t" want[i] "\t" got[i] "\t" orig[i]; exit }
        }'
}

# field NAME: the words a message uses for a field.
field() {
    case "$1" in
    id) echo "the customer id" ;;
    name) echo "the name" ;;
    email) echo "the email address" ;;
    suburb) echo "the suburb" ;;
    postcode) echo "the postcode" ;;
    order) echo "the order number" ;;
    account) echo "the old account number" ;;
    *) echo "a field" ;;
    esac
}

# explain PROBE GOT MISS: why GOT, the command's output for probe row PROBE,
# is wrong. MISS is what to say when the row's phone is left as it was.
explain() {
    eval "line=\$probe_$1 want=\$want_$1 names=\$names_$1"
    d=$(diag "$want" "$2" "$names" "$line")
    if [ "$d" = commas ]; then
        echo "your command adds or removes a comma, so the fields after it move: $line becomes $2. Put back in the replacement every comma your pattern matches"
        return
    fi
    name=$(printf '%s' "$d" | cut -f 1)
    w=$(printf '%s' "$d" | cut -f 2)
    g=$(printf '%s' "$d" | cut -f 3)
    o=$(printf '%s' "$d" | cut -f 4)
    if [ "$name" != phone ]; then
        if [ "$o" = "$w" ]; then
            case "$o" in
            0*)
                echo "your command changes $(field "$name") $o to $g: it starts with 0, but a phone has ten digits. Count them in your pattern, and only the phone changes"
                return
                ;;
            esac
        fi
        echo "your command changes $(field "$name") ($o becomes $g): only the phone may change. Match the phone by its shape, a whole field that starts with 0 and holds ten digits"
        return
    fi
    if [ -z "$o" ]; then
        echo "your command turns an empty phone into $g: a row with no phone stays as it is"
    elif [ "$g" = "$o" ]; then
        echo "your command $3"
    elif [ "$(printf '%s' "$g" | tr -cd '*' | wc -c | tr -d ' ')" != 7 ]; then
        echo "your command gives $g for $o: show seven stars, then the last three digits"
    elif printf '%s' "$g" | grep -q ' '; then
        echo "your command gives $g for $o: drop the spaces, so the stars and the last three digits sit together, as $w"
    else
        echo "your command gives $g for $o, where it should be $w: seven stars, then the number's last three digits"
    fi
}

# first_diff WANTFILE GOTFILE: "N<tab>want<tab>got" for the first line
# that differs, or nothing.
first_diff() {
    awk 'NR == FNR { w[FNR] = $0; n = FNR; next }
         { g[FNR] = $0; m = FNR }
         END {
             for (i = 1; i <= (n > m ? n : m); i++)
                 if (w[i] != g[i]) { print i "\t" w[i] "\t" g[i]; exit }
         }' "$1" "$2"
}

# --- mask.txt ------------------------------------------------------------
check_mask() {
    if [ ! -f mask.txt ]; then
        fail "there's no mask.txt in the work folder yet: save your sed command in it, on one line, with printf '%s\\n' 's/.../.../' > mask.txt"
        return 1
    fi
    n=$(norm mask.txt | wc -l | tr -d ' ')
    if [ "$n" = 0 ]; then
        fail "mask.txt is empty: save your sed command in it, on one line, with printf '%s\\n' 's/.../.../' > mask.txt"
        return 1
    fi
    if [ "$n" != 1 ]; then
        fail "mask.txt should hold your command on one line, but it has $n lines"
        return 1
    fi
    if tr -d '\r\n\t' <mask.txt | LC_ALL=C grep -q '[[:cntrl:]]'; then
        fail "mask.txt holds a control character, probably where a \\1 should be: some shells' echo turns \\1 into one. Save the command with printf '%s\\n' 's/.../.../' > mask.txt, which writes it exactly"
        return 1
    fi
    cmd=$(norm mask.txt | sed 's/^[[:space:]]*//')
    case "$cmd" in
    sed\ * | sed)
        fail "mask.txt holds the whole sed line: save only the command that goes inside the quotes, starting s/"
        return 1
        ;;
    \"*\" | \'*\')
        fail "mask.txt has quotes round the command: save only what's inside them. printf '%s\\n' 's/.../.../' > mask.txt drops the quotes for you"
        return 1
        ;;
    esac
    if printf '%s' "$cmd" | grep -q -F -e '\d' -e '\w' -e '\s' -e '\b'; then
        fail "your command uses \\d, \\w, \\s or \\b, which GNU sed and macOS's sed read differently: write the characters themselves, such as [0-9] and a space"
        return 1
    fi
    if ! apply "x" >/dev/null; then
        fail "sed can't read the command in mask.txt: try it with sed -E in the terminal to see sed's message"
        return 1
    fi
    cmd_runs=yes
    starter_ok=no
    if [ "$(run "$LESSON_DIR/customers.csv")" = "$(cat "$LESSON_DIR/check-data/want-a.csv")" ]; then
        starter_ok=yes
    fi
    for p in plain spaced land land_plain empty darwin quoted second account; do
        eval "line=\$probe_$p want=\$want_$p"
        got=$(apply "$line")
        if [ "$got" = "$want" ]; then
            continue
        fi
        case "$p" in
        plain) miss="misses a mobile number written without spaces, such as 0491573087" ;;
        spaced) miss="misses a number written with spaces, such as 0491 574 632: allow a space between the groups of digits" ;;
        land) miss="misses a landline written with spaces, two digits, then four and four, such as 03 5550 0187" ;;
        land_plain) miss="misses a landline written without spaces, such as 0255500234" ;;
        quoted) miss="misses the phone on a row whose name holds a comma, inside quotes, so the phone isn't the fourth field there: find it by its shape, not by counting commas" ;;
        account) miss="misses the phone after an old account number, which starts with 0 too: a phone has ten digits" ;;
        *) miss="misses a phone in the second column: find the phone by its shape, not by its column" ;;
        esac
        why=$(explain "$p" "$got" "$miss")
        if [ "$starter_ok" = yes ]; then
            fail "your command works on customers.csv, but not on rows it hasn't seen: $why"
        else
            fail "$why"
        fi
        return 1
    done
    run "$LESSON_DIR/check-data/customers.csv" >"$TOP/b.csv"
    d=$(first_diff "$LESSON_DIR/check-data/want-b.csv" "$TOP/b.csv")
    if [ -n "$d" ]; then
        fail "on the check's other customer list, line $(printf '%s' "$d" | cut -f 1) should be $(printf '%s' "$d" | cut -f 2) but your command gives $(printf '%s' "$d" | cut -f 3)"
        return 1
    fi
    if [ "$starter_ok" != yes ]; then
        run "$LESSON_DIR/customers.csv" >"$TOP/a.csv"
        d=$(first_diff "$LESSON_DIR/check-data/want-a.csv" "$TOP/a.csv")
        fail "on customers.csv, line $(printf '%s' "$d" | cut -f 1) should be $(printf '%s' "$d" | cut -f 2) but your command gives $(printf '%s' "$d" | cut -f 3)"
        return 1
    fi
    return 0
}

# --- customers-masked.csv ------------------------------------------------
check_masked() {
    if [ ! -f customers.csv ] || [ "$(norm customers.csv)" != "$(norm "$LESSON_DIR/customers.csv")" ]; then
        fail "customers.csv has changed: press Reset to get it back, and leave it as it is. Write the masked copy to a new file with >, never with sed -i"
        return
    fi
    f=customers-masked.csv
    if [ ! -f "$f" ]; then
        fail "there's no customers-masked.csv yet: run your command on customers.csv and save its output, ending > customers-masked.csv"
        return
    fi
    norm "$f" >"$TOP/got.csv"
    if [ ! -s "$TOP/got.csv" ]; then
        fail "customers-masked.csv is empty: did sed get customers.csv, and your command in double quotes, as \"\$(cat mask.txt)\"?"
        return
    fi
    norm "$LESSON_DIR/check-data/want-a.csv" >"$TOP/want.csv"
    if cmp -s "$TOP/got.csv" "$TOP/want.csv"; then
        return
    fi
    if [ "$(cat "$TOP/got.csv")" = "$(norm "$LESSON_DIR/customers.csv")" ]; then
        fail "customers-masked.csv is the same as customers.csv: no phone is masked. Did sed get your command, as \"\$(cat mask.txt)\"?"
        return
    fi
    if [ "$(head -n 1 "$TOP/got.csv")" != "$(head -n 1 "$TOP/want.csv")" ]; then
        fail "customers-masked.csv should start with the header line, id,name,email,phone,suburb,postcode,last_order, as customers.csv does"
        return
    fi
    n=$(wc -l <"$TOP/got.csv" | tr -d ' ')
    if [ "$n" != 41 ]; then
        fail "customers-masked.csv has $n lines, but customers.csv has 41: keep every row, the header too"
        return
    fi
    if [ "$mask_ok" = yes ]; then
        fail "customers-masked.csv isn't what your command gives: run it on customers.csv again and save its output with > customers-masked.csv"
        return
    fi
    if [ "$cmd_runs" = yes ]; then
        run "$LESSON_DIR/customers.csv" >"$TOP/mine.raw"
        norm "$TOP/mine.raw" >"$TOP/mine.csv"
        if cmp -s "$TOP/got.csv" "$TOP/mine.csv"; then
            fail "customers-masked.csv is what your command gives, so it's wrong in the same way: fix the command in mask.txt, then run it again"
            return
        fi
    fi
    d=$(first_diff "$TOP/want.csv" "$TOP/got.csv")
    fail "line $(printf '%s' "$d" | cut -f 1) of customers-masked.csv should be $(printf '%s' "$d" | cut -f 2), not $(printf '%s' "$d" | cut -f 3)"
}

cmd=
cmd_runs=no
mask_ok=no
if check_mask; then
    mask_ok=yes
fi
check_masked
exit 0
