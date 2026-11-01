#!/usr/bin/env bash
# Smoke test for one package: scripts/package/smoke.sh <archive>
# Accepts .tar.gz, .zip (needs unzip), .deb and .rpm. A .deb or .rpm is installed when
# run as root (a throwaway container) and otherwise unpacked into a temp dir. It then:
#   1. runs `trainer --version` and compares it with the Cargo version;
#   2. starts `trainer local` on a free port with a temp data dir and NO --modules, so the
#      lessons must come from the package itself (a package without them fails here);
#   3. GETs / (200);
#   4. saves a python lesson's solution and POSTs a check, until it passes. The first check
#      waits for the app to compile python.wasm in the background (13-33 s, cached in the
#      data folder), so it polls for up to SMOKE_PY_TIMEOUT seconds (default 180).
# Needs only bash (with /dev/tcp), tar, sed and grep: no curl or python, so it runs in a
# bare ubuntu or fedora container. TRAINER_PYTHON_WASI is unset, so the package's own
# runtime is what gets found.
set -u
ARCHIVE="${1:?usage: smoke.sh <archive>}"
ARCHIVE="$(cd "$(dirname "$ARCHIVE")" && pwd)/$(basename "$ARCHIVE")"
REPO="$(cd "$(dirname "$0")/../.." && pwd)"
TIMEOUT="${SMOKE_PY_TIMEOUT:-180}"
LESSON_MODULE=python
LESSON_KEY=division
LESSON_DIR=02-calculations/04-division
WORK="$(mktemp -d)"
PID=""
cleanup() { [ -n "$PID" ] && kill "$PID" 2>/dev/null; wait 2>/dev/null; rm -rf "$WORK"; }
trap cleanup EXIT
fail() { echo "SMOKE FAIL: $*" >&2; [ -f "$WORK/app.log" ] && tail -20 "$WORK/app.log" >&2; exit 1; }

WANT="$(sed -n 's/^version = "\(.*\)"/\1/p' "$REPO/Cargo.toml" | head -1)"
mkdir -p "$WORK/x"
case "$ARCHIVE" in
  *.tar.gz) tar -xzf "$ARCHIVE" -C "$WORK/x" || fail "untar"
            BIN="$(find "$WORK/x" \( -name trainer -o -name trainer.exe \) -type f | head -1)" ;;
  *.zip)    command -v unzip >/dev/null || fail "unzip not installed"
            unzip -q "$ARCHIVE" -d "$WORK/x" || fail "unzip"
            BIN="$(find "$WORK/x" \( -name trainer -o -name trainer.exe \) -type f | head -1)" ;;
  *.deb)    if [ "$(id -u)" = 0 ]; then dpkg -i "$ARCHIVE" >/dev/null || fail "dpkg -i"; BIN=/usr/bin/trainer
            else dpkg-deb -x "$ARCHIVE" "$WORK/x" || fail "dpkg-deb -x"; BIN="$WORK/x/usr/bin/trainer"; fi ;;
  *.rpm)    if [ "$(id -u)" = 0 ]; then rpm -i --nodigest --nosignature "$ARCHIVE" >/dev/null || fail "rpm -i"; BIN=/usr/bin/trainer
            else (cd "$WORK/x" && rpm2cpio "$ARCHIVE" | cpio -idm 2>/dev/null) || fail "rpm2cpio"; BIN="$WORK/x/usr/bin/trainer"; fi ;;
  *) fail "unsupported archive type: $ARCHIVE" ;;
esac
[ -n "$BIN" ] && [ -x "$BIN" ] || fail "no trainer binary in $ARCHIVE"
unset TRAINER_PYTHON_WASI

GOT="$("$BIN" --version | awk '{print $NF}')"
[ "$GOT" = "$WANT" ] || fail "version: got '$GOT', want '$WANT'"
echo "version ok: $GOT"

# A free port: ask the OS by letting the app bind 0 is not possible before it prints,
# so pick one in the ephemeral range that is not in use.
PORT=""
for _ in $(seq 1 50); do
  p=$((20000 + RANDOM % 20000))
  if ! (exec 3<>"/dev/tcp/127.0.0.1/$p") 2>/dev/null; then PORT=$p; break; fi
done
[ -n "$PORT" ] || fail "no free port"
# Run from the temp dir: a ./modules in the current folder must not stand in for the package's.
(cd "$WORK" && exec "$BIN" local --port "$PORT" --data-dir "$WORK/data") >"$WORK/app.log" 2>&1 &
PID=$!

# http METHOD PATH [BODY]: prints the status line, then the body, from a raw HTTP/1.1 call.
http() {
  local method="$1" path="$2" body="${3:-}"
  exec 3<>"/dev/tcp/127.0.0.1/$PORT" || return 1
  printf '%s %s HTTP/1.1\r\nHost: 127.0.0.1:%s\r\nOrigin: http://127.0.0.1:%s\r\nContent-Type: application/json\r\nContent-Length: %s\r\nConnection: close\r\n\r\n%s' \
    "$method" "$path" "$PORT" "$PORT" "$(printf %s "$body" | wc -c)" "$body" >&3
  cat <&3
  exec 3<&- 3>&-
}

for _ in $(seq 1 60); do
  R="$(http GET / 2>/dev/null)"
  case "$R" in HTTP/1.1\ 200*) break ;; esac
  kill -0 "$PID" 2>/dev/null || fail "app exited"
  sleep 0.5
done
case "$R" in HTTP/1.1\ 200*) echo "GET / ok (port $PORT)" ;; *) fail "GET / did not answer 200: ${R%%$'\r'*}" ;; esac

# A fresh data folder has no learner yet; the first run of the app creates one by name.
R="$(http POST /api/learner '{"name":"Smoke"}')"
case "$R" in HTTP/1.1\ 2*) ;; *) fail "creating a learner: ${R%%$'\r'*}" ;; esac

SOL="$REPO/modules/$LESSON_MODULE/solutions/$LESSON_DIR/main.py"
[ -f "$SOL" ] || fail "missing solution $SOL"
# JSON-escape the file: backslash, quote, tab, then newlines to \n.
CONTENT="$(sed -e 's/\\/\\\\/g' -e 's/"/\\"/g' -e 's/\t/\\t/g' "$SOL" | awk 'BEGIN{ORS="\\n"} {print}')"
R="$(http PUT "/api/lessons/$LESSON_MODULE/$LESSON_KEY/files/main.py" "{\"content\":\"$CONTENT\"}")"
case "$R" in HTTP/1.1\ 2*) ;; *) fail "saving main.py: ${R%%$'\r'*}" ;; esac

START=$SECONDS
while :; do
  R="$(http POST "/api/lessons/$LESSON_MODULE/$LESSON_KEY/check" '{}')"
  case "$R" in *'"passed":true'*) echo "python check passed after $((SECONDS - START)) s"; break ;; esac
  [ $((SECONDS - START)) -lt "$TIMEOUT" ] || fail "python check did not pass in ${TIMEOUT} s; last answer: ${R##*$'\r\n\r\n'}"
  kill -0 "$PID" 2>/dev/null || fail "app exited during check"
  sleep 3
done
echo "SMOKE OK: $(basename "$ARCHIVE")"
