# git-init: the work folder itself is the top of a repository, on any branch name.
. "$MODULE_DIR/_lib/gitcheck.sh"

if [ ! -d "$WORK_DIR/.git" ]; then
    # A repository one or two folders down: git init run in the wrong place.
    inner=$(cd "$WORK_DIR" && find . -mindepth 2 -maxdepth 3 -name .git 2>/dev/null | head -n 1)
    if [ -n "$inner" ]; then
        where=${inner%/.git}
        where=${where#./}
        fail "There's a repository in the $where folder, but not in the work folder itself. Press Reset, then run git init where the terminal starts."
        exit 0
    fi
fi
need_repo "There's no Git repository in the work folder yet."
exit 0
