#!/usr/bin/env bash
# Fails if any crate in Cargo.lock has a licence outside the allowlist below, or no licence at all
# (unless the crate is listed, with a reason, in deny-licences.txt at the repo root).
# Reads `cargo metadata --format-version 1 --locked`; needs cargo and python3. Run from anywhere.
set -euo pipefail
cd "$(dirname "$0")/.."

meta="$(mktemp)"
trap 'rm -f "$meta"' EXIT
cargo metadata --format-version 1 --locked > "$meta"

META_FILE="$meta" ALLOW_FILE="deny-licences.txt" python3 - <<'PY'
import json, os, re, sys

ALLOWED = {
    "MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "0BSD", "Unicode-3.0",
    "Unicode-DFS-2016", "Zlib", "CC0-1.0", "MPL-2.0", "BSL-1.0", "CDLA-Permissive-2.0",
}
# An exception may follow a licence only as `<allowed> WITH LLVM-exception`.
EXCEPTIONS = {"LLVM-exception"}

# Crates permitted to have no licence field: "name  # reason".
no_licence_ok = {}
with open(os.environ["ALLOW_FILE"]) as f:
    for line in f:
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        name, _, reason = line.partition("#")
        if not reason.strip():
            sys.exit(f"deny-licences.txt: '{name.strip()}' has no reason after '#'")
        no_licence_ok[name.strip()] = reason.strip()

def problems(expr):
    """Licence identifiers in an SPDX expression that are not allowlisted."""
    # Old crates.io expressions use "/" for OR.
    expr = expr.replace("/", " OR ")
    tokens = re.findall(r"[()]|[^\s()]+", expr)
    bad, i = [], 0
    while i < len(tokens):
        t = tokens[i]
        if t in ("(", ")", "AND", "OR"):
            i += 1
        elif t == "WITH":
            if i + 1 >= len(tokens) or tokens[i + 1] not in EXCEPTIONS:
                bad.append("WITH " + (tokens[i + 1] if i + 1 < len(tokens) else "?"))
            i += 2
        else:
            if t not in ALLOWED:
                bad.append(t)
            i += 1
    return bad

with open(os.environ["META_FILE"]) as f:
    packages = json.load(f)["packages"]
failures = []
for p in sorted(packages, key=lambda p: (p["name"], p["version"])):
    lic = p.get("license")
    label = f'{p["name"]} {p["version"]}'
    if not lic:
        if p["name"] in no_licence_ok:
            continue
        failures.append(f"{label}: no license field (licence_file={p.get('license_file')})")
        continue
    bad = problems(lic)
    # An OR expression passes if at least one alternative is wholly allowlisted.
    if bad and " OR " in lic.replace("/", " OR "):
        alts = [a.strip(" ()") for a in re.split(r"\s+OR\s+", lic.replace("/", " OR "))]
        if any(not problems(a) for a in alts):
            continue
    if bad:
        failures.append(f"{label}: {lic}  (not allowlisted: {', '.join(bad)})")

print(f"checked {len(packages)} packages")
if failures:
    print("FAIL: licence check found packages outside the allowlist:")
    for f in failures:
        print("  " + f)
    sys.exit(1)
print("ok")
PY
