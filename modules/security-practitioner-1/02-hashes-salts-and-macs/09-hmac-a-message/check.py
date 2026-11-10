"""hmac-a-message: one verdict per message, valid or forged, in order, worked out
with HMAC-SHA256 and compared with hmac.compare_digest.

main.py is run with key, messages and tags swapped three times: the starter's, a set
with a message changed after tagging, and another key.
"""

import hashlib
import hmac
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402
import cryptocheck as cc  # noqa: E402

path = cc.work_path()
KEY = "lsk_test_P7rW2kQ9xL4mT8vB3nF6hJ1d"
OTHER_KEY = "lsk_test_Zx81QwErTy5UiOp3AsDf7GhJ"


def tag(key, message):
    return hmac.new(key.encode(), message.encode(), hashlib.sha256).hexdigest()


STARTER = [
    "pay-run 2026-11-13 approved",
    "bank details changed: ben",
    "pay-run 2026-11-20 approved",
]
STARTER_TAGS = [tag(KEY, STARTER[0]), tag(KEY, "bank details changed: joy"), tag(KEY, STARTER[2])]
SECOND = ["leave approved: lucia", "pay-run 2026-11-27 approved", "super rate 12% confirmed"]
SECOND_TAGS = [tag(KEY, "leave approved: lucio"), tag(KEY, SECOND[1]), tag(KEY, SECOND[2])]
CASES = [
    (KEY, STARTER, STARTER_TAGS, "with the starter's messages"),
    (KEY, SECOND, SECOND_TAGS, "with another set of messages"),
    # The same messages and tags, checked with another key: the first two were made
    # with this key, the third with the old one.
    (OTHER_KEY, SECOND, [tag(OTHER_KEY, SECOND[0]), tag(OTHER_KEY, SECOND[1]), SECOND_TAGS[2]], "with another key"),
]


def verdicts(key, messages, tags):
    return ["valid" if hmac.compare_digest(tag(key, m), t) else "forged" for m, t in zip(messages, tags)]


def run():
    if not cc.calls(path, "compare_digest"):
        return "compare each tag with hmac.compare_digest(a, b), not ==: its timing doesn't give the tag away"
    if cc.compares_values(path):
        return "a tag is still compared with == or !=: use hmac.compare_digest for every tag comparison"
    outputs = []
    for key, messages, tags, label in CASES:
        printed = checkkit.run_with(path, {"key": key, "messages": messages, "tags": tags}, label)
        got = [line.strip().lower() for line in printed.strip().splitlines() if line.strip()]
        want = verdicts(key, messages, tags)
        outputs.append(got)
        if got == want:
            continue
        if len(outputs) > 1 and got == outputs[0]:
            return f"{label}, main.py printed the same verdicts as for the starter's: work each one out from the key, the message and its tag"
        if not got:
            return f"{label}, main.py printed nothing: print valid or forged for each message"
        if len(got) != len(messages):
            return f"{label}, main.py printed {len(got)} lines: print one verdict per message, {len(messages)} in all"
        bad = [v for v in got if v not in ("valid", "forged")]
        if bad:
            return f"{label}, main.py printed {bad[0]!r}: print only valid or forged"
        if all(v == "forged" for v in got):
            return f"{label}, every message came out forged: make each tag with hmac.new(key, message, hashlib.sha256), key first, both encoded"
        return f"{label}, the verdicts are {', '.join(got)}, which isn't right: compare each message's HMAC with its own tag"
    return None


msg = run()
checkkit.report([msg] if msg else [])
