# first-script: hello.sh starts with a bash or sh shebang and, run with bash in
# a copy of the work folder, prints exactly the two lines.
. "$MODULE_DIR/_lib/shellcheck.sh"

script_ready hello.sh || exit 0

# Line 1: #! then a path ending in /bash or /sh, or /usr/bin/env bash (or sh).
line1=$(head -n 1 hello.sh)
case $line1 in
'#!'*) ;;
*)
    if grep -q '^#!' hello.sh; then
        fail "the shebang must be line 1 of hello.sh, with nothing above it, not even a blank line"
    else
        fail "line 1 of hello.sh should be the shebang: #!/usr/bin/env bash"
    fi
    exit 0
    ;;
esac
if ! printf '%s\n' "$line1" | grep -Eq '^#![[:space:]]*(/[^[:space:]]*/env[[:space:]]+(bash|sh)|/[^[:space:]]*/(bash|sh))[[:space:]]*$'; then
    fail "the shebang on line 1 should name bash: #!/usr/bin/env bash"
    exit 0
fi

run_copy hello.sh
want='Larkspur ops kit
Ready.'
if [ "$(norm "$RUN_OUT")" != "$want" ]; then
    if [ -s "$RUN_ERR" ]; then
        fail "bash reported an error running hello.sh — press Run to see it"
    else
        fail "hello.sh should print exactly two lines, Larkspur ops kit then Ready. (with its full stop), and nothing else"
    fi
elif [ "$RUN_CODE" != 0 ]; then
    fail "hello.sh printed the right lines but then failed (exit code $RUN_CODE) — press Run to see why"
fi
exit 0
