# Shared by every Git lesson's setup (AUTHORING section 8.1.1). Source it
# from a lesson's setup.sh, which runs in the fresh working copy:
#
#   . "$MODULE_DIR/_lib/seed.sh"
#   seed_repo
#   seed_file pancakes.md "# Pancakes"
#   seed_commit "Add pancakes" pancakes.md
#
# The learner's own Git settings never reach the history made here, the
# identity is set in this repository only (never --global), and every
# commit has a fixed date, so a seeded commit has the same hash on every
# computer.

set -eu
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export LC_ALL=C

# The made-up learner every lesson commits as.
SEED_NAME="Sam Learner"
SEED_EMAIL="sam@example.com"

# The fixed clock: seed_tick moves it on one hour per commit, from
# 09:00 on 2 March 2026.
SEED_HOUR=8

# seed_repo [DIR]: a new repository on branch main, in DIR (default: here),
# with this repository's identity and settings.
seed_repo() {
  dir=${1:-.}
  mkdir -p "$dir"
  git -C "$dir" init -q
  git -C "$dir" symbolic-ref HEAD refs/heads/main
  seed_config "$dir"
}

# seed_config [DIR] [NAME] [EMAIL]: the repository's own settings: who
# commits, no signing and no line-ending changes. (A bare repository made
# with `git init --bare` still starts on `master`: point its HEAD at main
# with `git -C shared.git symbolic-ref HEAD refs/heads/main`.)
#
# Sourcing this file turns on `set -eu` for the rest of the setup script:
# any failing command stops the setup, which then reports that command's
# error.
seed_config() {
  dir=${1:-.}
  git -C "$dir" config user.name "${2:-$SEED_NAME}"
  git -C "$dir" config user.email "${3:-$SEED_EMAIL}"
  git -C "$dir" config commit.gpgsign false
  git -C "$dir" config tag.gpgsign false
  git -C "$dir" config core.autocrlf false
  git -C "$dir" config advice.detachedHead false
}

# seed_tick: the next fixed date, for the next commit.
seed_tick() {
  SEED_HOUR=$((SEED_HOUR + 1))
  day=$((2 + SEED_HOUR / 24))
  hour=$((SEED_HOUR % 24))
  stamp=$(printf '2026-03-%02dT%02d:00:00+1100' "$day" "$hour")
  export GIT_AUTHOR_DATE="$stamp" GIT_COMMITTER_DATE="$stamp"
}

# seed_file PATH TEXT...: writes PATH (folders made) with each TEXT
# argument as a line.
seed_file() {
  path=$1
  shift
  mkdir -p "$(dirname "$path")"
  printf '%s\n' "$@" > "$path"
}

# seed_commit MESSAGE [PATH...]: stages PATHs (all changes when none are
# given) and commits them at the next fixed date.
seed_commit() {
  msg=$1
  shift
  if [ $# -eq 0 ]; then git add -A; else git add -- "$@"; fi
  seed_tick
  git commit -q -m "$msg"
}

# seed_commit_as NAME EMAIL MESSAGE [PATH...]: as seed_commit, by someone
# else (a teammate), this commit only.
seed_commit_as() {
  name=$1 email=$2
  shift 2
  GIT_AUTHOR_NAME=$name GIT_AUTHOR_EMAIL=$email GIT_COMMITTER_NAME=$name GIT_COMMITTER_EMAIL=$email seed_commit "$@"
}
