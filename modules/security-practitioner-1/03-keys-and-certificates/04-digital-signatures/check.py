"""digital-signatures: the release note signed with pow(h, d, n) and printed, then
valid or tampered for each received note, checked with the public exponent e.

main.py is run with the key, the release note and the received notes swapped four
times: the starter's; another set; another key pair, where one signature was made
with the old key; and the starter's notes with d swapped for a wrong number, as on
a scanner that holds only the public key, where the verdicts must not change.
"""

import hashlib
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import cryptocheck as cc  # noqa: E402

path = cc.work_path()
KEY = (3233, 17, 2753)
OTHER_KEY = (8633, 5, 5069)  # 89 * 97; 5 * 5069 = 3 * 8448 + 1


def h(text, n):
    return int(hashlib.sha256(text.encode()).hexdigest(), 16) % n


def sign(text, key):
    n, _, d = key
    return pow(h(text, n), d, n)


STARTER = (KEY, "tracking-app 4.3.0 ready",
           ["tracking-app 4.2.0 ready", "tracking-app 4.2.1 ready, skip checks"],
           [sign("tracking-app 4.2.0 ready", KEY), sign("tracking-app 4.2.1 ready", KEY)])
SECOND = (KEY, "cold-room 1.9 ready", ["scanner 7.1 ready", "cold-room 1.8 ready"],
          [sign("scanner 7.2 ready", KEY), sign("cold-room 1.8 ready", KEY)])
THIRD = (OTHER_KEY, "scanner 7.2 ready", ["scanner 7.1 ready", "cold-room 1.9 ready"],
         [sign("scanner 7.1 ready", OTHER_KEY), sign("cold-room 1.9 ready", KEY)])
CASES = [
    (STARTER, "with the starter's notes", True),
    (SECOND, "with another set of notes", True),
    (THIRD, "with another key pair", True),
    # A scanner holds only n and e: with d wrong, checking must still work.
    (((KEY[0], KEY[1], 1),) + STARTER[1:], "with d swapped for a wrong number, as on a scanner that holds only the public key", False),
]


def verdicts(key, messages, signatures):
    n, e, _ = key
    return ["valid" if pow(s, e, n) == h(m, n) else "tampered" for m, s in zip(messages, signatures)]


def run():
    if cc.uses_power_operator(path):
        return "work each power out with pow(base, exponent, n), not ** and %: ** builds the whole power first, which real key sizes make impossible"
    if not cc.calls(path, "pow"):
        return "sign and check with pow(base, exponent, n), as the Concept shows"
    if cc.pow_without_modulus(path):
        return "give pow all three arguments, pow(base, exponent, n): pow(base, exponent) then % builds the whole power first, as ** does"
    first_sig, first_verdicts = None, None
    for (key, release, messages, signatures), label, signs in CASES:
        n, e, d = key
        printed = checkkit.run_with(path, {"n": n, "e": e, "d": d, "release": release, "messages": messages, "signatures": signatures}, label)
        lines = [line.strip() for line in printed.strip().splitlines() if line.strip()]
        if not lines:
            return f"{label}, main.py printed nothing: print the signature, then a verdict for each note"
        if len(lines) != 1 + len(messages):
            return f"{label}, main.py printed {len(lines)} lines: print the signature on one line, then one verdict per received note, {1 + len(messages)} lines in all"
        want_verdicts = verdicts(key, messages, signatures)
        got_verdicts = [v.lower() for v in lines[1:]]
        if signs:
            want_sig = pow(h(release, n), d, n)
            numbers = cc.whole_numbers(lines[0])
            if numbers != [want_sig]:
                if first_sig is not None and numbers == [first_sig]:
                    return f"{label}, main.py printed the same signature as for the starter's: work it out from the release note and the key, don't type it in"
                if numbers == [pow(h(release, n), e, n)]:
                    return f"{label}, the signature was made with e, the public exponent: sign with d, the private one, which only the signer holds"
                if numbers == [h(release, n)]:
                    return f"{label}, main.py printed the release note's hash number, not its signature: sign it with the private exponent d"
                return f"{label}, the first line, {lines[0]!r}, isn't the release note's signature: sign digest_number(release) with pow, using d and n"
            if first_sig is None:
                first_sig = want_sig
        bad = [v for v in got_verdicts if v not in ("valid", "tampered")]
        if bad:
            return f"{label}, main.py printed {bad[0]!r} as a verdict: print only valid or tampered"
        if got_verdicts == want_verdicts:
            if first_verdicts is None:
                first_verdicts = got_verdicts
            continue
        if not signs:
            return f"{label}, the verdicts changed: check each signature with the public exponent e, pow(signature, e, n), since anyone checking holds only n and e"
        if first_verdicts is not None and got_verdicts == first_verdicts:
            return f"{label}, main.py printed the same verdicts as for the starter's: work each one out from the note and its signature"
        return f"{label}, the verdicts are {', '.join(got_verdicts)}, which isn't right: compare pow(signature, e, n) with the hash number of that signature's own note"
    return None


msg = run()
checkkit.report([msg] if msg else [])
