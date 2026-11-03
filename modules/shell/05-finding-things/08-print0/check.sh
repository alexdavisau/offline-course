# print0: no .bak file is left under "Project Notes", and every other file is untouched.
. "$MODULE_DIR/_lib/shellcheck.sh"

d="Project Notes"
if ! has_dir "$d"; then
    fail "the Project Notes folder has gone — press Reset and delete only the .bak files"
    exit 0
fi
if [ -n "$(find "$d" -name '*.bak' 2>/dev/null)" ]; then
    fail "there are still .bak files under Project Notes. Plain xargs splits names at spaces, and every path here has one (Project Notes itself): use find's -print0 with xargs -0"
fi
holds "$d/old draft.md" "Old draft of the depot plan." || fail "old draft.md has gone or changed — press Reset and delete only the .bak files"
holds "$d/minutes 3 Nov.md" "Minutes, 3 November." || fail "minutes 3 Nov.md has gone or changed — press Reset and delete only the .bak files"
holds "$d/plan.md" "Depot plan." || fail "plan.md has gone or changed — press Reset and delete only the .bak files"
holds "$d/Depot Visits/sydney visit.md" "Sydney depot visit." || fail "sydney visit.md has gone or changed — press Reset and delete only the .bak files"
exit 0
