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

class Bad(Exception):
    pass

def acceptable(expr):
    """True when the SPDX expression can be satisfied with allowlisted
    licences only: OR needs one side, AND needs both, WITH needs an
    allowlisted licence and exception. A syntax error raises Bad, so an
    expression the parser can't read fails closed."""
    # Old crates.io expressions use "/" for OR.
    tokens = re.findall(r"[()]|[^\s()]+", expr.replace("/", " OR "))
    pos = 0

    def peek():
        return tokens[pos] if pos < len(tokens) else None

    def take():
        nonlocal pos
        if pos >= len(tokens):
            raise Bad("unexpected end")
        pos += 1
        return tokens[pos - 1]

    def atom():
        t = take()
        if t == "(":
            v = disjunction()
            if take() != ")":
                raise Bad("missing )")
            return v
        if t in ("AND", "OR", "WITH", ")"):
            raise Bad(f"unexpected {t}")
        ok = t in ALLOWED
        if peek() == "WITH":
            take()
            exc = take()
            ok = ok and exc in EXCEPTIONS
        return ok

    def conjunction():
        v = atom()
        while peek() == "AND":
            take()
            v = atom() and v
        return v

    def disjunction():
        v = conjunction()
        while peek() == "OR":
            take()
            v = conjunction() or v
        return v

    v = disjunction()
    if pos != len(tokens):
        raise Bad(f"unexpected {tokens[pos]}")
    return v

if os.environ.get("LICENCE_SELFTEST"):
    cases = {
        "MIT": True, "MIT OR Apache-2.0": True, "MIT/Apache-2.0": True,
        "Apache-2.0 WITH LLVM-exception": True, "Apache-2.0 WITH Other": False,
        "(MIT OR Apache-2.0) AND Unicode-3.0": True,
        "GPL-3.0 AND (MIT OR Apache-2.0)": False, "(MIT OR Apache-2.0) AND GPL-3.0": False,
        "GPL-3.0 OR MIT": True, "GPL-2.0 WITH Classpath-exception-2.0 OR MIT": True,
        "GPL-2.0 WITH Classpath-exception-2.0": False, "GPL-3.0": False,
        "(MIT": None, "MIT Apache-2.0": None, "MIT AND": None, ")": None,
    }
    for e, want in cases.items():
        try:
            got = acceptable(e)
        except Bad:
            got = None
        if got != want:
            sys.exit(f"selftest: {e!r} gave {got}, want {want}")
    print("selftest ok")
    sys.exit(0)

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
    try:
        ok = acceptable(lic)
    except Bad as e:
        failures.append(f"{label}: {lic}  (unreadable expression: {e})")
        continue
    if not ok:
        failures.append(f"{label}: {lic}  (not allowlisted)")

print(f"checked {len(packages)} packages")
if failures:
    print("FAIL: licence check found packages outside the allowlist:")
    for f in failures:
        print("  " + f)
    sys.exit(1)
print("ok")
PY
