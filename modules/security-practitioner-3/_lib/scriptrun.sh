# Shared helpers for the check.sh of part 3's script lessons (Automation
# and orchestration): Write a drift report, Add a guardrail and the leaver
# project. Source it with:  . "$MODULE_DIR/_lib/scriptrun.sh"
#
# A check never runs the learner's script in the working copy: run_copy
# copies the work folder to a fresh temporary folder, applies the lesson's
# swaps there (hidden inputs, a disabled.txt left from last night), and runs
# the script with bash, so the working copy is never changed and typed-in
# answers fail on the hidden inputs. The script runs with a wc first on
# PATH that pads its counts with spaces, as macOS's wc does, so a count
# that only works with GNU wc fails here too.
#
# Checks see only what the script does (its output, exit code and files),
# never what was typed. POSIX sh only (sh, dash, bash, macOS sh); BSD and
# GNU tools alike.
set -f
LC_ALL=C
export LC_ALL

# fail MSG: prints one {"fail": "..."} line, escaped so it's valid JSON.
# Messages never quote what is inside a learner's file.
fail() {
    printf '{"fail": "%s"}\n' "$(printf '%s' "$1" | tr '\n\t\r' '   ' | tr -d '\000-\010\013-\037\177' | sed 's/\\/\\\\/g; s/"/\\"/g')"
}

# norm FILE: carriage returns and blanks at either end of each line gone,
# blank lines dropped.
norm() {
    tr -d '\r' <"$1" | sed 's/[[:space:]]*$//; s/^[[:space:]]*//' | awk 'NF'
}

# lines_in FILE: how many non-blank lines FILE has (0 if it's missing).
lines_in() {
    if [ -f "$1" ]; then norm "$1" | awk 'END { print NR }'; else echo 0; fi
}

# script_ready NAME: NAME exists, has a command that isn't a comment, the
# shebang or a set line, and has no carriage returns. Otherwise prints one
# fail line and returns 1.
script_ready() {
    if [ ! -f "$1" ]; then
        fail "there's no $1 in the work folder: press Reset to get it back"
        return 1
    fi
    if [ -z "$(grep -v '^[[:space:]]*#' "$1" | grep -v '^[[:space:]]*set[[:space:]]' | tr -d ' \t\r\n')" ]; then
        fail "$1 has no commands yet: write the steps in it, then press Run to try it"
        return 1
    fi
    if LC_ALL=C grep -q "$(printf '\r')" "$1"; then
        fail "$1 has Windows line endings, which bash can't read: save it with Unix (LF) line endings"
        return 1
    fi
    if ! command -v bash >/dev/null 2>&1; then
        fail "couldn't find bash to run $1"
        return 1
    fi
    return 0
}

_RUN_TOP=
_RUN_N=0
_run_broke() {
    fail "couldn't copy the work folder"
    exit 0
}
run_cleanup() {
    if [ -n "$_RUN_TOP" ]; then rm -rf "$_RUN_TOP"; fi
    _RUN_TOP=
}

# run_copy SWAP SCRIPT ARGS...: copies the work folder to a fresh folder,
# runs the shell text SWAP there (the lesson's swaps; may be empty), then
# runs bash SCRIPT ARGS in it with stdin empty and the padding wc first on
# PATH. Leaves RUN_DIR (the copy), RUN_OUT and RUN_ERR (files holding stdout
# and stderr) and RUN_CODE (the exit code). Everything goes when the check
# exits. Copies left by a check its timeout killed are swept after a day.
run_copy() {
    if [ -z "$_RUN_TOP" ]; then
        find "${TMPDIR:-/tmp}/" -maxdepth 1 -type d -name 'scriptrun.*' -mtime +0 \
            -exec rm -rf {} + 2>/dev/null
        _RUN_TOP=$(mktemp -d "${TMPDIR:-/tmp}/scriptrun.XXXXXX" 2>/dev/null) || _run_broke
        trap run_cleanup EXIT
        mkdir "$_RUN_TOP/bin" || _run_broke
        _real_wc=$(command -v wc)
        cat >"$_RUN_TOP/bin/wc" <<SHIM
#!/bin/sh
# The check's wc: the real one, with each count padded to 8 places, as
# macOS's wc prints it ("       6" for wc -l < file).
out=\$('$_real_wc' "\$@") || exit \$?
printf '%s\n' "\$out" | awk '{ s = ""; for (i = 1; i <= NF; i++) { if (\$i ~ /^[0-9]+\$/) s = s sprintf("%8s", \$i); else s = s " " \$i } print s }'
SHIM
        chmod 755 "$_RUN_TOP/bin/wc"
    fi
    _swap=$1
    shift
    _RUN_N=$((_RUN_N + 1))
    _rc=$_RUN_TOP/$_RUN_N
    mkdir "$_rc" 2>/dev/null || _run_broke
    cp -pR . "$_rc/work" 2>/dev/null || _run_broke
    RUN_DIR=$_rc/work
    if [ -n "$_swap" ]; then
        (cd "$RUN_DIR" && set +f && eval "$_swap") >/dev/null 2>&1
    fi
    RUN_OUT=$_rc/out
    RUN_ERR=$_rc/err
    (
        cd "$RUN_DIR" || exit 1
        PATH=$_RUN_TOP/bin:$PATH
        export PATH
        exec bash "$@"
    ) </dev/null >"$RUN_OUT" 2>"$RUN_ERR"
    RUN_CODE=$?
    return 0
}

# unbound: the last run stopped on a variable that was never set.
unbound() {
    grep -q 'unbound variable' "$RUN_ERR"
}
