"""decode-a-token: main.py prints the payload of the token in `token`, its middle
part decoded from Base64url, exactly: the decoded bytes as UTF-8 text, with no
reformatting.

main.py runs twice with `token` swapped in: the starter's token, whose payload needs
one = of padding, and a second token the lesson never shows, for another person,
whose payload needs two. Each payload holds a "?" placed so that its Base64url has a
"_", which the standard alphabet's b64decode can't read. The likely mistakes get
their own messages: the header or the signature decoded instead of the payload,
bytes printed, the JSON rewritten by json.dumps or printed as a dict, the starter's
payload typed in, and a decode that trips on the alphabet or the padding. The
decode is strict about padding on every Python, as before 3.15 (see below).
"""

import ast
import base64
import json
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

HEADER = '{"alg":"HS256","typ":"JWT"}'
SIGNATURE = "lsk_test_P1aceh0lderS1gnatureX9q2"
STARTER = (
    '{"sub":"kmori","name":"Kenji Mori","role":"finance-ops",'
    '"iss":"https://login.larkspur-freight.example","aud":"tracking-app",'
    '"picture":"https://larkspur-freight.example/staff?id=4",'
    '"iat":1793750400,"exp":1793754000,"jti":"a3f9"}'
)
SECOND = (
    '{"sub":"alima","name":"Ana Lima","role":"developer",'
    '"iss":"https://login.larkspur-freight.example","aud":"booking",'
    '"picture":"https://larkspur-freight.example/staff?id=9",'
    '"iat":1793761200,"exp":1793764800,"jti":"b7c250"}'
)


def b64u(text):
    return base64.urlsafe_b64encode(text.encode("utf-8")).rstrip(b"=").decode("ascii")


def make_token(payload):
    return ".".join([b64u(HEADER), b64u(payload), b64u(SIGNATURE)])


CASES = [
    (STARTER, "with the starter's token"),
    (SECOND, "with the check's second token, for another person"),
]

DECODE_HELP = (
    "a token's parts are Base64url, with - and _ in place of + and /, and no = padding: decode the "
    "part with base64.urlsafe_b64decode, after adding = signs until its length is a multiple of 4"
)

# A decode that trips on the alphabet or the padding crashes main.py, and checkkit
# reports the crash. Add what to do to that line.
_real_report = checkkit.report


def _report(failures):
    out = []
    for f in failures:
        if any(k in f for k in ("Incorrect padding", "Invalid base64", "Non-base64", "Excess data")):
            f = f"{f}: {DECODE_HELP}"
        out.append(f)
    _real_report(out)


checkkit.report = _report

# Python 3.15 made urlsafe_b64decode accept a part with its = padding missing;
# every earlier Python, and b64decode on all of them, raises "Incorrect
# padding". main.py runs in this interpreter, so the check decodes as the
# older Pythons do: code that leaves the padding off fails here on every
# Python, as it would under Run on 3.11 to 3.14.
_urlsafe = base64.urlsafe_b64decode


def _strict_urlsafe(s):
    try:
        return _urlsafe(s, padded=True)
    except TypeError as e:
        if "padded" not in str(e):
            raise
        return _urlsafe(s)


base64.urlsafe_b64decode = _strict_urlsafe


def same_json(text, payload):
    try:
        return json.loads(text) == json.loads(payload)
    except ValueError:
        return False


def same_dict(text, payload):
    try:
        return ast.literal_eval(text) == json.loads(payload)
    except (ValueError, SyntaxError, TypeError, MemoryError, RecursionError):
        return False


def problem(got, payload, label, second):
    if got == payload:
        return None
    if not got:
        return f"{label}, main.py printed nothing: print the decoded payload"
    if second and got == STARTER:
        return (f"{label}, main.py printed the starter token's payload: decode the token in token, "
                "don't type the text in")
    if got == HEADER:
        return (f"{label}, main.py printed the header, the first part: the payload is the middle part, "
                'token.split(".")[1]')
    if got == SIGNATURE:
        return (f"{label}, main.py printed the signature, the third part: the payload is the middle part, "
                'token.split(".")[1]')
    if got.startswith(("b'", 'b"')):
        return (f"{label}, main.py printed bytes (b'...'): turn them into text with "
                '.decode("utf-8") before printing')
    if same_json(got, payload):
        return (f"{label}, main.py printed the right data, but not as the token holds it: print the "
                "decoded text itself, not json.dumps of it, which adds spaces and can reorder or escape it")
    if same_dict(got, payload):
        return (f"{label}, main.py printed a Python dict: print the decoded text itself, not "
                "what json.loads makes of it")
    if payload in got:
        return f"{label}, main.py printed the payload with something else: print only the payload"
    return (f"{label}, main.py didn't print the payload exactly: split the token on dots, "
            "decode the middle part and print that text")


def run():
    for i, (payload, label) in enumerate(CASES):
        printed = checkkit.run_with(path, {"token": make_token(payload)}, label)
        msg = problem(printed.strip(), payload, label, i > 0)
        if msg:
            return msg
    return None


msg = run()
checkkit.report([msg] if msg else [])
