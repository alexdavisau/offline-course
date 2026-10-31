#!/usr/bin/env bash
# Phase 10 gates. Runs every gate, continues past failures, prints a summary table.
# Exit non-zero if any gate failed. GATES_SKIP_WINDOWS=1 skips the Windows cargo check.
# GATES_REQUIRE_WINDOWS=1 turns any Windows-check skip (no target, no cross compiler or zig,
# or GATES_SKIP_WINDOWS) into a FAIL; by default a skip does not fail the run.
# Per-gate logs go to $GATES_LOG_DIR (default: a fresh temp dir, path printed at the end).
cd "$(dirname "$0")/.." || exit 2
LOG_DIR="${GATES_LOG_DIR:-$(mktemp -d)}"
mkdir -p "$LOG_DIR"
LOG_DIR="$(cd "$LOG_DIR" && pwd)"
MAIN="$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")"
# The Python sandbox runtime is untracked, so a worktree lacks it. Fall back to the main checkout's.
if [ -z "${TRAINER_PYTHON_WASI:-}" ] && [ ! -f third_party/python-wasi/runtime/python.wasm ]; then
  if [ -f "$MAIN/third_party/python-wasi/runtime/python.wasm" ]; then
    export TRAINER_PYTHON_WASI="$MAIN/third_party/python-wasi/runtime"
    echo "using sandbox runtime from $TRAINER_PYTHON_WASI"
  fi
fi
# tools/tester/node_modules (playwright) is untracked too; link the main checkout's copy if the worktree lacks it.
if [ ! -d tools/tester/node_modules ] && [ -d "$MAIN/tools/tester/node_modules" ]; then
  ln -s "$MAIN/tools/tester/node_modules" tools/tester/node_modules
  EXCL="$(git rev-parse --path-format=absolute --git-path info/exclude)"
  mkdir -p "$(dirname "$EXCL")"
  grep -qxF 'tools/tester/node_modules' "$EXCL" 2>/dev/null || echo 'tools/tester/node_modules' >> "$EXCL"
  echo "linked tools/tester/node_modules from $MAIN"
fi
NAMES=(); RESULTS=(); COUNTS=(); DETAILS=(); FAILED=0
# Failures that are environment or scheduled-fix issues, not regressions (test names, last path segment).
# lesson_link_rules left the list once tests/web_links.rs named its files (Node 22+ refuses a folder).
KNOWN_FAILURES=()

# count_cargo: sum "N passed; M failed" over all "test result:" lines.
count_cargo() { awk '/^test result:/{p+=$4; f+=$6; i+=$8} END{printf "%d passed, %d failed, %d ignored", p, f, i}' "$1"; }
count_node() { awk '/^(# |ℹ )pass /{p=$NF} /^(# |ℹ )fail /{f=$NF} END{printf "%d passed, %d failed", p, f}' "$1"; }

# gate NAME COUNTER CMD...   (COUNTER: cargo | node | none)
gate() {
  local name="$1" counter="$2"; shift 2
  local log="$LOG_DIR/$(echo "$name" | tr -c 'A-Za-z0-9\n' '_').log"
  echo ">> $name"
  local failing="" d=""
  if "$@" >"$log" 2>&1; then r=PASS; else r=FAIL; fi
  case "$counter" in cargo) c=$(count_cargo "$log");; node) c=$(count_node "$log");; *) c="-";; esac
  if [ "$r" = FAIL ] && [ "$counter" = cargo ]; then
    failing=$(grep -E '^test .* \.\.\. FAILED' "$log" | awk '{print $2}' | sort -u | tr '\n' ' ')
    failing="${failing% }"
    if [ -n "$failing" ]; then
      local n known=1 k hit
      for n in $failing; do
        hit=0; for k in ${KNOWN_FAILURES[@]+"${KNOWN_FAILURES[@]}"}; do [ "${n##*::}" = "$k" ] && hit=1; done
        [ $hit = 1 ] || known=0
      done
      [ $known = 1 ] && r="FAIL (known only)"
      d="failed: $failing"
    fi
  fi
  [ "$r" = FAIL ] && FAILED=1
  NAMES+=("$name"); RESULTS+=("$r"); COUNTS+=("$c"); DETAILS+=("$d")
  echo "   $r ($c) log: $log"
  [ -n "$d" ] && echo "   $d"
  return 0
}
skip() { NAMES+=("$1"); RESULTS+=("SKIP"); COUNTS+=("$2"); DETAILS+=(""); echo ">> $1: SKIPPED ($2)"; }
# skip_windows REASON: a skip, or a FAIL under GATES_REQUIRE_WINDOWS=1.
skip_windows() {
  if [ "${GATES_REQUIRE_WINDOWS:-0}" = 1 ]; then
    NAMES+=("windows check"); RESULTS+=("FAIL"); COUNTS+=("$1"); DETAILS+=("GATES_REQUIRE_WINDOWS=1: a skip fails")
    FAILED=1; echo ">> windows check: FAIL (GATES_REQUIRE_WINDOWS=1, would skip: $1)"
  else
    skip "windows check" "$1"
  fi
}

gate "fmt" none cargo fmt --check
gate "clippy default" none cargo clippy --all-targets -- -D warnings
gate "clippy sandbox" none cargo clippy --all-targets --features sandbox -- -D warnings
gate "clippy no-default+sandbox" none cargo clippy --all-targets --no-default-features --features sandbox -- -D warnings
gate "test default" cargo cargo test --no-fail-fast
gate "test sandbox" cargo cargo test --no-fail-fast --features sandbox
gate "test no-default+sandbox" cargo cargo test --no-fail-fast --no-default-features --features sandbox
gate "pty (ignored)" cargo cargo test --no-fail-fast --test pty -- --ignored
gate "node tests/js" node node --test tests/js/*.test.mjs
UNIT=()
for f in tools/tester/test/*.test.mjs; do
  case "$f" in *.e2e.test.mjs) ;; *) [ -f "$f" ] && UNIT+=("$f");; esac
done
if [ "${#UNIT[@]}" -eq 0 ]; then
  echo ">> node tester unit: FAIL (no unit test files found)"
  NAMES+=("node tester unit"); RESULTS+=("FAIL"); COUNTS+=("no unit test files found"); DETAILS+=(""); FAILED=1
else
  gate "node tester unit" node node --test "${UNIT[@]}"
fi
gate "validate modules" none bash -c 'cargo run -q -- validate modules/*'

if [ "${GATES_SKIP_WINDOWS:-0}" = 1 ]; then
  skip_windows "GATES_SKIP_WINDOWS=1"
elif ! command -v rustup >/dev/null || ! rustup target list --installed | grep -qx x86_64-pc-windows-gnu; then
  skip_windows "target x86_64-pc-windows-gnu not installed"
elif [ -z "${CC_x86_64_pc_windows_gnu:-}" ] && ! command -v x86_64-w64-mingw32-gcc >/dev/null && ! command -v zig >/dev/null; then
  skip_windows "no mingw-w64 gcc and no zig (ring needs a C cross compiler)"
else
  if [ -z "${CC_x86_64_pc_windows_gnu:-}" ] && ! command -v x86_64-w64-mingw32-gcc >/dev/null; then
    ZW="$LOG_DIR/zigwrap"; mkdir -p "$ZW"
    # cc-rs adds --target=x86_64-pc-windows-gnu, which zig rejects; drop it and pass zig's own spelling.
    cat > "$ZW/cc" <<'WRAP'
#!/bin/sh
for a; do shift; case "$a" in --target=*) ;; *) set -- "$@" "$a";; esac; done
exec zig cc -target x86_64-windows-gnu "$@"
WRAP
    printf '#!/bin/sh\nexec zig ar "$@"\n' > "$ZW/ar"
    chmod +x "$ZW/cc" "$ZW/ar"
    export CC_x86_64_pc_windows_gnu="$ZW/cc" AR_x86_64_pc_windows_gnu="$ZW/ar"
    echo "windows check: using zig cc wrappers in $ZW"
  fi
  gate "windows check" none cargo check --target x86_64-pc-windows-gnu --features local,sandbox
fi

echo; echo "== Gates summary =="
printf '%-28s %-18s %s\n' GATE RESULT COUNTS
for i in "${!NAMES[@]}"; do
  printf '%-28s %-18s %s\n' "${NAMES[$i]}" "${RESULTS[$i]}" "${COUNTS[$i]}"
  [ -n "${DETAILS[$i]}" ] && printf '    %s\n' "${DETAILS[$i]}"
done
echo "logs: $LOG_DIR"
exit $FAILED
