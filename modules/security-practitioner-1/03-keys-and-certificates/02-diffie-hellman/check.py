"""diffie-hellman: both public values and both keys worked out with pow, the two
keys equal, and the shared key printed once.

main.py is run with p, g and the two secrets swapped four times: the starter's
numbers and three hidden sets. Each run must set larkspur_public, hollin_public,
larkspur_key and hollin_key to the right values and print the key on one line.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import cryptocheck as cc  # noqa: E402

path = cc.work_path()
# (p, g, larkspur_secret, hollin_secret). Each gives a different shared key, and
# in each, a side that used its own public value gets a key that differs from
# the other side's.
CASES = [(23, 5, 6, 15), (29, 2, 9, 13), (101, 3, 37, 64), (467, 2, 153, 197)]
NAMES = ["larkspur_public", "hollin_public", "larkspur_key", "hollin_key"]


def expected(p, g, a, b):
    la, ho = pow(g, a, p), pow(g, b, p)
    key = pow(ho, a, p)
    return {"larkspur_public": la, "hollin_public": ho, "larkspur_key": key, "hollin_key": key}


def run():
    if cc.uses_power_operator(path):
        return "work each power out with pow(base, exponent, p), not ** and %: ** builds the whole power first, which real key sizes make impossible"
    if not cc.calls(path, "pow"):
        return "work each value out with pow(base, exponent, p), as the Concept shows"
    if cc.pow_without_modulus(path):
        return "give pow all three arguments, pow(base, exponent, p): pow(base, exponent) then % builds the whole power first, as ** does"
    if "hollin_secret" in cc.assigned_names(path, "larkspur_key"):
        return "larkspur_key uses hollin_secret, which never leaves Hollin: work it out from hollin_public and larkspur_secret"
    if "larkspur_secret" in cc.assigned_names(path, "hollin_key"):
        return "hollin_key uses larkspur_secret, which never leaves Larkspur: work it out from larkspur_public and hollin_secret"
    if "larkspur_key" in cc.assigned_names(path, "hollin_key"):
        return "hollin_key is copied from larkspur_key: work it out on Hollin's side, from larkspur_public and hollin_secret, so the check can see both sides agree"
    if "hollin_key" in cc.assigned_names(path, "larkspur_key"):
        return "larkspur_key is copied from hollin_key: work it out on Larkspur's side, from hollin_public and larkspur_secret, so the check can see both sides agree"
    first = None
    for p, g, a, b in CASES:
        label = f"with p = {p}, g = {g}, larkspur_secret = {a}, hollin_secret = {b}"
        m, printed = cc.run_and_load(path, {"p": p, "g": g, "larkspur_secret": a, "hollin_secret": b}, label)
        want = expected(p, g, a, b)
        if first is None:
            first = want
        missing = [n for n in NAMES if not hasattr(m, n)]
        if missing:
            return f"main.py should set {', '.join(NAMES)}, as its comments say: {missing[0]} is missing"
        got = {n: getattr(m, n) for n in NAMES}
        for n in ("larkspur_public", "hollin_public"):
            if got[n] != want[n]:
                if want is not first and got[n] == first[n]:
                    return f"{label}, {n} is still {got[n]!r}, as for the starter's numbers: work it out from p, g and the secret, don't type it in"
                side = n.split("_")[0]
                return f"{label}, {n} is {got[n]!r}, which isn't g raised to {side}_secret, mod p"
        if got["larkspur_key"] != got["hollin_key"]:
            return f"{label}, the two sides got different keys ({got['larkspur_key']!r} and {got['hollin_key']!r}): each side raises the other side's public value to its own secret, mod p"
        if got["larkspur_key"] != want["larkspur_key"]:
            if want is not first and got["larkspur_key"] == first["larkspur_key"]:
                return f"{label}, the keys are still {got['larkspur_key']!r}, as for the starter's numbers: work them out with pow, don't type them in"
            return f"{label}, both keys are {got['larkspur_key']!r}, which isn't the key these numbers give: raise the other side's public value to your own secret, mod p"
        lines = [line.strip() for line in printed.strip().splitlines() if line.strip()]
        if not lines:
            return f"{label}, main.py printed nothing: print the shared key"
        if len(lines) > 1:
            return f"{label}, main.py printed {len(lines)} lines: print the shared key once, on one line"
        numbers = cc.whole_numbers(lines[0])
        if numbers != [want["larkspur_key"]]:
            if want is not first and numbers == [first["larkspur_key"]]:
                return f"{label}, main.py printed {lines[0]!r}, the same key as for the starter's numbers: print the key it worked out, don't type it in"
            if numbers in ([want["larkspur_public"]], [want["hollin_public"]]):
                return f"{label}, main.py printed a public value, {lines[0]!r}: print the shared key"
            if numbers and all(n == want["larkspur_key"] for n in numbers):
                return f"{label}, main.py printed {lines[0]!r}: both sides share one key, so print it once"
            return f"{label}, main.py printed {lines[0]!r}, which isn't the shared key: print the key both sides worked out"
    return None


msg = run()
checkkit.report([msg] if msg else [])
