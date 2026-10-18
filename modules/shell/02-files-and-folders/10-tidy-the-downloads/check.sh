# Checks one goal of the tidy-the-downloads project, named by the first argument.
# Every path is relative to the work folder; names are compared case-exactly.
# The starting lines are written here, never read from the starter files.
. "$MODULE_DIR/_lib/shellcheck.sh"

d=downloads
case_note="names are case-sensitive, so keep every name in lower case"

# line_of NAME: the one line each starting file holds.
line_of() {
    case $1 in
    beach.jpg) echo "beach photo" ;;
    cat.jpg) echo "cat photo" ;;
    rates.pdf) echo "council rates notice" ;;
    tax.pdf | tax-copy.pdf) echo "tax return" ;;
    installer.dmg) echo "app installer" ;;
    song.mp3) echo "favourite song" ;;
    esac
}

# placed NAME FOLDER: downloads/FOLDER/NAME holds NAME's starting line.
placed() {
    _n=$1
    _f=$2
    if holds "$d/$_f/$_n" "$(line_of "$_n")"; then
        return 0
    fi
    if has_file "$d/$_f/$_n"; then
        fail "$_n in $_f has changed — press Reset to start again"
        return 1
    fi
    if has_file "$d/$_f"; then
        fail "$_f is a file, not a folder, so $_n can't go inside it — press Reset, and make the folders first"
        return 1
    fi
    if has_any_case "$d" "$_n"; then
        fail "$_n is still loose in downloads"
        return 1
    fi
    for _o in pictures documents music; do
        if [ "$_o" != "$_f" ] && has_dir "$d/$_o" && has_any_case "$d/$_o" "$_n"; then
            fail "$_n is in $_o — it belongs in $_f"
            return 1
        fi
    done
    if has_dir "$d/$_f" && has_any_case "$d/$_f" "$_n"; then
        fail "$_n in $_f has different capital letters — $case_note"
    elif has_any_case . "$_n"; then
        fail "$_n is next to downloads, not inside it — press Reset and work inside downloads"
    else
        fail "$_n isn't in $_f — press Reset if it has gone"
    fi
    return 1
}

if ! has_dir "$d"; then
    fail "the downloads folder has gone — press Reset to get it back"
    exit 0
fi

case "$1" in
folders)
    for f in pictures documents music; do
        if has_dir "$d/$f"; then
            continue
        elif has_file "$d/$f"; then
            fail "downloads has a file called $f, not a folder: a file was moved or copied to that name before the folder existed. Press Reset, and make the folders first"
        elif has_dir "$f"; then
            fail "$f is next to downloads, not inside it — make it inside downloads"
        elif has_dir_any_case "$d" "$f"; then
            fail "the $f folder has different capital letters — $case_note"
        else
            fail "downloads has no $f folder yet"
        fi
    done
    ;;
pictures)
    placed beach.jpg pictures
    placed cat.jpg pictures
    ;;
documents)
    placed rates.pdf documents
    placed tax.pdf documents
    ;;
song)
    placed song.mp3 music
    ;;
installer)
    if has_any_case "$d" installer.dmg; then
        fail "installer.dmg is still there — delete it with rm"
    elif [ -n "$(find . -iname installer.dmg -print 2>/dev/null | head -n 1)" ]; then
        fail "installer.dmg was moved, not deleted — rm deletes it"
    fi
    ;;
tax-copy)
    c="$d/documents/tax-copy.pdf"
    if holds "$c" "$(line_of tax.pdf)"; then
        if has_file "$d/documents/tax.pdf"; then
            :
        elif [ -n "$(find . -iname tax.pdf -print 2>/dev/null | head -n 1)" ]; then
            fail "tax-copy.pdf is in documents, but tax.pdf isn't beside it yet"
        else
            fail "tax.pdf has gone: cp keeps the original. Press Reset to start again"
        fi
    elif has_file "$c"; then
        fail "tax-copy.pdf doesn't hold the same text as tax.pdf — make it with cp"
    elif has_any_case "$d" tax-copy.pdf; then
        fail "tax-copy.pdf is loose in downloads — it goes inside documents"
    elif has_dir "$d/documents" && has_any_case "$d/documents" tax-copy.pdf; then
        fail "tax-copy.pdf has different capital letters — $case_note"
    else
        fail "tax-copy.pdf is missing"
    fi
    ;;
tidy)
    for n in beach.jpg cat.jpg rates.pdf tax.pdf installer.dmg song.mp3 tax-copy.pdf; do
        if has_any_case "$d" "$n"; then
            fail "downloads still holds $n"
        fi
    done
    n=$(stray_count "$d" "pictures documents music beach.jpg cat.jpg rates.pdf tax.pdf installer.dmg song.mp3 tax-copy.pdf")
    if [ "$n" -eq 1 ]; then
        fail "downloads holds 1 other item — it should hold only pictures, documents and music"
    elif [ "$n" -gt 1 ]; then
        fail "downloads holds $n other items — it should hold only pictures, documents and music"
    fi
    ;;
*)
    fail "unknown goal $1"
    ;;
esac
exit 0
