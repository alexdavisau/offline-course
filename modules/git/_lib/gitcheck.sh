# Shared by every Git lesson's check (AUTHORING section 5.5). Source it
# from a lesson's check.sh, which runs in the working copy:
#
#   . "$MODULE_DIR/_lib/gitcheck.sh"
#   need_repo
#   [ "$(commit_count)" -ge 1 ] || fail "Make a commit first."
#
# Each problem is one fail line. The check reads the repository only: it
# never writes (no index refresh, no lock files), and the learner's own Git
# settings can't change its verdict.

export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 GIT_OPTIONAL_LOCKS=0
export LC_ALL=C GIT_PAGER=cat PAGER=cat
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE 2>/dev/null || true

FAILED=0

# fail MESSAGE: one fail line, escaped (AUTHORING section 5.5).
fail() {
  printf '{"fail": "%s"}\n' "$(printf '%s' "$1" | tr '\n\t' '  ' | sed 's/\\/\\\\/g; s/"/\\"/g')"
  FAILED=1
}

# g ARGS...: git in the working copy (or REPO, when set), errors hidden.
g() {
  git -C "${REPO:-$WORK_DIR}" "$@" 2>/dev/null
}

# need_repo [MESSAGE]: stop here, with one fail line, unless there is a
# repository at REPO (default: the working copy itself).
need_repo() {
  top=$(g rev-parse --show-toplevel) || top=""
  want=$(cd "${REPO:-$WORK_DIR}" 2>/dev/null && pwd -P) || want=""
  if [ -z "$top" ] || [ "$(cd "$top" && pwd -P)" != "$want" ]; then
    fail "${1:-There's no Git repository in this lesson's folder yet.}"
    exit 0
  fi
}

# commit_count [REF]: how many commits REF (default HEAD) has; 0 when none.
commit_count() {
  g rev-list --count "${1:-HEAD}" || echo 0
}

# has_commits: whether HEAD names a commit yet.
has_commits() {
  g rev-parse --verify -q HEAD^{commit} >/dev/null
}

# head_branch: the current branch's name, empty when HEAD is detached.
head_branch() {
  g symbolic-ref -q --short HEAD || true
}

# branch_exists NAME
branch_exists() {
  g show-ref --verify -q "refs/heads/$1"
}

# tag_exists NAME
tag_exists() {
  g show-ref --verify -q "refs/tags/$1"
}

# file_at REF PATH: the file's text in that commit (empty when it isn't there).
file_at() {
  g show "$1:$2" || true
}

# in_commit REF PATH: whether that commit holds PATH.
in_commit() {
  g cat-file -e "$1:$2"
}

# subjects [REF]: each commit's first line, newest first.
subjects() {
  g log --format=%s "${1:-HEAD}" || true
}

# changed_in REF: the paths that commit changed against its first parent
# (against nothing for a first commit).
changed_in() {
  g diff-tree --no-commit-id --name-only -r --root "$1" || true
}

# staged: paths staged for the next commit.
staged() {
  g diff --cached --name-only || true
}

# unstaged: tracked paths changed but not staged.
unstaged() {
  g diff --name-only || true
}

# untracked: files Git isn't tracking and isn't ignoring.
untracked() {
  g ls-files --others --exclude-standard || true
}

# clean_tree: nothing staged, nothing changed, nothing untracked.
clean_tree() {
  [ -z "$(g status --porcelain)" ]
}

# merging: whether a merge is in progress (conflicts not yet committed or aborted).
merging() {
  g rev-parse -q --verify MERGE_HEAD >/dev/null
}

# rebasing: whether a rebase is in progress.
rebasing() {
  gd=$(g rev-parse --absolute-git-dir) || return 1
  [ -d "$gd/rebase-merge" ] || [ -d "$gd/rebase-apply" ]
}

# bisecting: whether a bisect session is still open.
bisecting() {
  gd=$(g rev-parse --absolute-git-dir) || return 1
  [ -f "$gd/BISECT_START" ]
}

# parents REF: how many parents that commit has (2 for a merge commit).
parents() {
  g rev-list --parents -n 1 "$1" | awk '{print NF - 1}'
}
