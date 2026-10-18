# globs: notes holds readme.md, shopping.txt and jokes.txt; cat.jpg stays at the top;
# no .txt file is left at the top. The lines are written here, not read from the starter.
. "$MODULE_DIR/_lib/shellcheck.sh"

shopping="milk, bread, eggs"
jokes="Why did the chicken cross the road?"
cat_line="a photo of the cat"
readme="Notes go here."
if ! has_dir notes; then
    fail "the notes folder has gone — press Reset to get it back"
    exit 0
fi
if has_any_case notes cat.jpg || ! has_any_case . cat.jpg; then
    fail "cat.jpg has moved — only the .txt files belong in notes. Press Reset and try a pattern that ends in .txt"
    exit 0
fi
holds cat.jpg "$cat_line" || fail "cat.jpg has changed — press Reset to start again"
holds notes/readme.md "$readme" || fail "notes/readme.md has gone or changed — press Reset to start again"
top=
inside=
for n in shopping.txt jokes.txt; do
    has_any_case . $n && top="$top $n"
    has_file notes/$n && inside="$inside $n"
done
top=${top# }
inside=${inside# }
case $top in
*" "*) top_says="${top% *} and ${top#* } are" ;;
*) top_says="$top is" ;;
esac
if [ -n "$top" ] && [ -n "$inside" ] && [ "$top" = "$inside" ]; then
    fail "$top_says still at the top as well as in notes — mv moves, cp copies. Press Reset and use mv"
elif [ "$top" = "shopping.txt jokes.txt" ]; then
    fail "nothing has moved yet — shopping.txt and jokes.txt are still at the top. Check both the pattern (written from the work folder, where the files are) and the folder's name, notes"
elif [ -n "$top" ]; then
    fail "$top_says still at the top — a pattern that ends in .txt moves every .txt file at once"
fi
if [ -z "$top" ]; then
    for n in shopping.txt jokes.txt; do
        if [ $n = shopping.txt ]; then want=$shopping; else want=$jokes; fi
        if ! has_file notes/$n; then
            if has_any_case notes $n; then
                fail "$n in notes has different capital letters — keep the names as they were"
            else
                fail "$n has gone from the top, but it isn't in notes — press Reset and try again"
            fi
        elif ! holds notes/$n "$want"; then
            fail "$n in notes has changed — press Reset to start again"
        fi
    done
fi
n=$(stray_count notes "readme.md shopping.txt jokes.txt")
[ "$n" -gt 0 ] && fail "notes holds something that doesn't belong — only readme.md and the .txt files go there. Press Reset to start again"
exit 0
