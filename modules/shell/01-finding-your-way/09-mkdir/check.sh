# mkdir: a folder recipes in the work folder, with a folder soups inside it.
# Names are case-exact. Files (such as the solution's keep.txt) are never looked at.
. "$MODULE_DIR/_lib/shellcheck.sh"

if has_dir recipes/soups; then
    exit 0
fi
if has_dir recipes; then
    if has_dir soups; then
        fail "soups is next to recipes, not inside it — put recipes/ in front of soups"
    elif has_file recipes/soups; then
        fail "soups inside recipes is a file, not a folder — press Reset, then make it with mkdir"
    elif has_any_case recipes soups; then
        fail "the folder inside recipes has different capital letters — names are case-sensitive, so use soups in lower case"
    else
        fail "recipes is there, but there's no folder called soups inside it yet"
    fi
elif has_file recipes; then
    fail "recipes is a file, not a folder — press Reset, then make it with mkdir"
elif has_dir soups/recipes; then
    fail "recipes is inside soups — it's the other way round: make recipes first, then soups inside it. Press Reset to start again"
elif has_any_case . recipes; then
    fail "there's a folder with different capital letters — names are case-sensitive, so use recipes in lower case"
else
    fail "no folder called recipes yet"
fi
exit 0
