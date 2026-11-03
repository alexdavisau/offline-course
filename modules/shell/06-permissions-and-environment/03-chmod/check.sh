# chmod: report.sh runnable by its owner only, and writable by nobody else;
# secrets.env exactly -rw-------.
# Target states, not changes, so a starter made 664 by the installer's umask
# (or 755 by WSL) is judged the same as one made 644.
. "$MODULE_DIR/_lib/shellcheck.sh"

r=kit/report.sh
s=kit/secrets.env
if ! has_file "$r" || ! has_file "$s"; then
    fail "kit/report.sh or kit/secrets.env has gone — press Reset to get them back"
    exit 0
fi
if looks_like_drvfs kit; then
    fail_drvfs
    exit 0
fi

# at MODE N: the Nth character of a 10-character mode.
at() { printf '%s' "$1" | cut -c"$2"; }

rp=$(perm_of "$r")
if [ "$(at "$rp" 4)" != x ]; then
    if [ "$(at "$rp" 7)" = x ] || [ "$(at "$rp" 10)" = x ]; then
        fail "only you should be able to run kit/report.sh: execute for u, its owner, and not for g or o"
    else
        fail "you can't run kit/report.sh yet — add execute for its owner"
    fi
elif [ "$(at "$rp" 7)" = x ] || [ "$(at "$rp" 10)" = x ]; then
    fail "the group or others can run kit/report.sh too — +x with nobody in front gives execute to all three; take theirs away with go-x"
elif [ "$(at "$rp" 2)" != r ]; then
    fail "you can't read kit/report.sh: a script has to be readable to run, so keep r for its owner"
fi
if [ "$(at "$rp" 6)" = w ] || [ "$(at "$rp" 9)" = w ]; then
    fail "the group or others can change kit/report.sh — anyone who can change a script can make it do anything: take their w away"
fi

sp=$(perm_of "$s")
if [ "$sp" != "-rw-------" ]; then
    if [ "$(printf '%s' "$sp" | cut -c5-10)" != "------" ]; then
        fail "the group or others can still do something with kit/secrets.env — = with nothing after it takes everything away"
    elif [ "$(at "$sp" 4)" != - ]; then
        fail "kit/secrets.env can be run, but it isn't a program — u=rw sets exactly read and write for you"
    else
        fail "you need to read and change kit/secrets.env yourself: keep r and w for its owner"
    fi
fi
exit 0
