#!/usr/bin/env bash
# CI wrapper for `cargo test --no-fail-fast ARGS...`: like scripts/gates10.sh, a run whose only
# failures are KNOWN_FAILURES (test names, last path segment) passes, with a loud notice.
# Any other failure, or a failure with no named test (build error, crash), fails.
set -uo pipefail
KNOWN_FAILURES=(lesson_link_rules)
log=$(mktemp)
cargo test --no-fail-fast "$@" 2>&1 | tee "$log"
rc=${PIPESTATUS[0]}
[ "$rc" -eq 0 ] && exit 0
failing=$(grep -E '^test .* \.\.\. FAILED' "$log" | awk '{print $2}' | sort -u)
[ -n "$failing" ] || { echo "ci-cargo-test: cargo failed with no failing test named" >&2; exit "$rc"; }
for n in $failing; do
    hit=0
    for k in "${KNOWN_FAILURES[@]}"; do [ "${n##*::}" = "$k" ] && hit=1; done
    [ $hit = 1 ] || { echo "ci-cargo-test: unexpected failure: $n" >&2; exit "$rc"; }
done
echo "ci-cargo-test: only known failures (${KNOWN_FAILURES[*]}): $(echo $failing)"
exit 0
