#!/usr/bin/env bash
# The course tester's nightly run (cron calls this; see
# tools/tester/README.md, "Nightly"). It tests the image the live
# `trainer` container runs, in a throwaway stack (compose.yml), then pushes
# the outcome to the Kuma monitor "Trainer: course tester nightly".
#   MODE=quick tools/tester/nightly/run-nightly.sh   # by hand, about 20 min
# Exit: the tester's own code (0 no problems, 1 problems, 2 harness failure);
# 2 when the stack never got as far as the tester; 124 when the run timed
# out; 130 when interrupted; 75 when another run holds the lock (nothing done);
# otherwise the failing step's code.
set -uo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
repo=$(cd "$here/../../.." && pwd)
export MODE=${MODE:-full}
# The deployer's paths and Kuma address come from the environment (cron or its
# wrapper sets them); there are no defaults.
#   TESTER_RESULTS_DIR      where run folders and history.db go
#   TESTER_LIVE_HOSTS       comma-separated live host names and IPv4s the tester
#                           must refuse (the scratch run uses --allow-remote-target)
# Optional: TESTER_MACHINE (the machine label in results, default "nightly").
# Optional, together: TESTER_KUMA_TOKEN_FILE (JSON file mapping monitor names
# to push tokens) and TESTER_KUMA_URL (the Kuma base URL, such as
# http://kuma-host:3001). Both unset: no push, one line in the log. Only one
# set: refused.
missing=""
for v in TESTER_RESULTS_DIR TESTER_LIVE_HOSTS; do
  [ -n "${!v:-}" ] || missing="$missing $v"
done
if [ -n "${TESTER_KUMA_TOKEN_FILE:-}" ] && [ -z "${TESTER_KUMA_URL:-}" ]; then missing="$missing TESTER_KUMA_URL(set with TESTER_KUMA_TOKEN_FILE)"; fi
if [ -z "${TESTER_KUMA_TOKEN_FILE:-}" ] && [ -n "${TESTER_KUMA_URL:-}" ]; then missing="$missing TESTER_KUMA_TOKEN_FILE(set with TESTER_KUMA_URL)"; fi
if [ -n "$missing" ]; then echo "run-nightly: not set:$missing (see tools/tester/README.md, \"Nightly\"); nothing done" >&2; exit 2; fi
export RESULTS_DIR=$TESTER_RESULTS_DIR
export TESTER_LIVE_HOSTS
export TESTER_MACHINE=${TESTER_MACHINE:-nightly}
state=$HOME/.local/state
log=$state/trainer-nightly.log
lock=$state/trainer-nightly.lock
kuma_tokens=${TESTER_KUMA_TOKEN_FILE:-}
kuma_monitor="Trainer: course tester nightly"
tester_uid=1001 # pwuser in mcr.microsoft.com/playwright:v1.64.0-noble
# The longest the tester may run before it is stopped and reported down: a
# quick run takes about 20 min, a full one several hours. NIGHTLY_TIMEOUT
# (timeout(1) syntax, such as 90m or 6h) overrides it.
if [ "$MODE" = full ]; then limit=${NIGHTLY_TIMEOUT:-6h}; else limit=${NIGHTLY_TIMEOUT:-90m}; fi
pwa_limit=${PWA_TIMEOUT:-20m} # the phone app's offline scenario, after the tester
header_limit=${HEADER_TIMEOUT:-20m} # every role's header (header_roles), after pwa_offline
log_keep_lines=50000 # the log is cut to its last lines once over 10 MB

mkdir -p "$state" "$RESULTS_DIR"
if [ "$(stat -c %s "$log" 2>/dev/null || echo 0)" -gt 10485760 ]; then
  tail -n "$log_keep_lines" "$log" >"$log.tmp" && mv "$log.tmp" "$log"
fi
exec >>"$log" 2>&1
say() { echo "$(date '+%Y-%m-%d %H:%M:%S %Z') $*"; }
compose() { docker compose -p trainer-nightly -f "$here/compose.yml" "$@"; }

code=0; step=""

# One run at a time: every run shares the trainer-nightly project, and its
# clean start and its exit would tear down another run's stack. Taken before
# any trap is set, so a run that is turned away touches nothing.
exec 9>"$lock"
if ! flock -n 9; then say "another run is already running (lock $lock held); skipped, nothing done"; exit 75; fi

push() { # STATUS MSG
  local tok
  if [ -z "$kuma_tokens" ]; then say "kuma: not configured (TESTER_KUMA_TOKEN_FILE and TESTER_KUMA_URL unset); not pushed"; return 0; fi
  if ! tok=$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))[sys.argv[2]])' "$kuma_tokens" "$kuma_monitor" 2>/dev/null); then
    say "kuma: no push token for \"$kuma_monitor\" in $kuma_tokens; not pushed"; return 0
  fi
  curl -fsS -m 15 -G "${TESTER_KUMA_URL%/}/api/push/$tok" --data-urlencode "status=$1" --data-urlencode "msg=$2" >/dev/null && say "kuma: pushed $1" || say "kuma: push failed"
}

# The admin password lives only in this 0600 file, read by compose's env_file.
envdir=${XDG_RUNTIME_DIR:-$HOME/.cache}
mkdir -p "$envdir"
NIGHTLY_ENV_FILE=$(umask 077 && mktemp "$envdir/trainer-nightly.XXXXXX") || { say "cannot make the env file in $envdir; nothing started"; push down "$MODE run failed: cannot make the env file in $envdir"; exit 1; }
export NIGHTLY_ENV_FILE
cleanup() {
  # compose needs TRAINER_IMAGE to load the project, even to take it down.
  TRAINER_IMAGE=${TRAINER_IMAGE:-unused} compose down -v --remove-orphans >/dev/null 2>&1 || say "cleanup: down -v failed; trainer-nightly containers or its volume may be left behind"
  rm -f "$NIGHTLY_ENV_FILE"
}
trap cleanup EXIT
# A trapped signal runs only once bash's foreground command ends, so the
# tester runs in the background (bounded) and is waited for: the wait ends at
# the signal, which stops the tester before the push and the cleanup.
child=""
on_signal() {
  say "interrupted by $1"
  if [ -n "$child" ]; then kill -TERM "$child" 2>/dev/null; wait "$child" 2>/dev/null; fi
  push down "$MODE run interrupted by $1${step:+ during $step}"
  exit 130
}
# GNU timeout where Ubuntu ships it under another name: the default on
# Ubuntu 25.10 (uutils 0.2.2) exits 125, not 124, on a timeout with --kill-after.
timeout_bin=$(command -v gnutimeout || command -v timeout)
bounded() { # COMMAND...: in the background, stopped after $limit (or $limit_for)
  "$timeout_bin" --signal=TERM --kill-after=60s "${limit_for:-$limit}" "$@" &
  child=$!
  wait "$child"
}
for sig in INT TERM HUP; do trap "on_signal $sig" "$sig"; done
printf 'TESTER_ADMIN_PASSWORD=%s\n' "$(head -c 32 /dev/urandom | base64 | tr -dc 'A-Za-z0-9' | head -c 32)" >"$NIGHTLY_ENV_FILE"

run() { step=$1; shift; "$@" || { code=$?; say "$step failed (exit $code)"; return 1; }; }

nightly() {
  say "start: $MODE run (time limit $limit)"
  local id tagged
  run "inspect the live trainer" eval 'TRAINER_IMAGE=$(docker container inspect -f "{{.Config.Image}}" trainer) && id=$(docker container inspect -f "{{.Image}}" trainer)' || return
  # The tag must still name the image the container runs: a moved tag would
  # test something else.
  tagged=$(docker image inspect -f '{{.Id}}' "$TRAINER_IMAGE" 2>/dev/null)
  if [ "$tagged" != "$id" ]; then step="inspect the live trainer"; code=2; say "$TRAINER_IMAGE is now $tagged, but the live trainer runs $id; not tested"; return; fi
  TESTER_COMMIT=$(git -C "$repo" rev-parse --short HEAD 2>/dev/null) || TESTER_COMMIT=""
  if [ -n "$TESTER_COMMIT" ] && [ -n "$(git -C "$repo" status --porcelain --untracked-files=no 2>/dev/null)" ]; then TESTER_COMMIT+="+dirty"; fi
  export TRAINER_IMAGE TESTER_COMMIT
  say "trainer image $TRAINER_IMAGE ($id), tester commit ${TESTER_COMMIT:-unknown}"
  run "clean start" compose down -v --remove-orphans || return
  run "build" compose build || return
  # Only this script's own superseded tester images, never anyone else's.
  docker image prune -f --filter label=org.offline-course.role=nightly-tester >/dev/null || say "prune of old tester images failed; carrying on"
  # The results folder must be the tester's (pwuser's) to write. No sudo
  # here, so a one-off root container from the image just built hands it over.
  if [ "$(stat -c %u "$RESULTS_DIR")" != "$tester_uid" ]; then
    run "chown the results" docker run --rm --network none --user 0 -v "$RESULTS_DIR:/results" --entrypoint chown trainer-nightly-tester:latest "$tester_uid:$tester_uid" /results || return
  fi
  # Only the tester is attached: init exiting 0 once the admin exists must
  # not count as "a container exited" and abort the run.
  run "tester" bounded docker compose -p trainer-nightly -f "$here/compose.yml" up --abort-on-container-exit --exit-code-from tester tester
  # The phone app's offline scenario (pwa_offline) runs next, on the same
  # scratch trainer, so Kuma goes down if offline sync breaks. A tester that
  # failed or timed out keeps its own code and step; a clean tester run that
  # is followed by a failing scenario reports the scenario's.
  if [ "$step" = tester ] && [ "$code" -eq 0 ]; then
    pwa_step
  fi
  # Every role's header and Admin tabs (header_roles) next, on the same
  # scratch trainer, so Kuma goes down if a role's header breaks. Only after
  # a clean pwa_offline: an earlier failure keeps its own code and step.
  if [ "$step" = pwa_offline ] && [ "$code" -eq 0 ]; then
    header_step
  fi
}
pwa_step() {
  # `up --abort-on-container-exit` stopped the scratch trainer with the tester;
  # start it again (no init: the admin already exists) and wait for healthy.
  run "pwa_offline (scratch trainer restart)" compose up -d --no-deps --wait --wait-timeout 120 trainer || return
  step="pwa_offline"
  limit_for=$pwa_limit run "pwa_offline" bounded docker compose -p trainer-nightly -f "$here/compose.yml" run --rm --no-deps pwa
}
header_step() {
  step="header_roles"
  limit_for=$header_limit run "header_roles" bounded docker compose -p trainer-nightly -f "$here/compose.yml" run --rm --no-deps header
}
nightly

# The tester's summary line and report, from its own output.
out=$(compose logs --no-log-prefix --no-color tester 2>/dev/null)
summary=$(grep -m1 '^== course tester:' <<<"$out" | sed 's/^== //; s/ ==$//')
report=$(grep -m1 '^report ' <<<"$out" | sed "s|^report *||; s|^/results|$RESULTS_DIR|")
if [ "$step" = tester ] && [ "$code" -eq 124 ]; then
  step="tester (timed out after $limit)"
elif [ "$step" = tester ] && [ "$code" -ne 0 ] && [ -z "$summary" ]; then
  # No summary line: init, the trainer or the tester's start failed, not the courses.
  say "no tester summary: the stack failed before the tester finished (compose exit $code)"
  step="stack start"; code=2
fi
if [ "$code" -eq 0 ]; then
  say "ok: $summary"
  push up "${summary:-course tester: ok}"
else
  say "failed at $step, exit $code; report ${report:-none}; the scratch trainer's last lines:"
  TRAINER_IMAGE=${TRAINER_IMAGE:-unused} compose logs --no-color --tail 40 init trainer 2>/dev/null
  push down "$MODE run failed at $step, exit $code; report ${report:-none}${summary:+; $summary}"
fi
exit "$code"
