"""validate-with-regex: valid_ref(text) returns True only for a whole parcel
reference, capital LK, a hyphen and exactly six digits 0 to 9, and False for
anything else.

The function is called on references and attacks the lesson never shows, so a
list of the shown values can't pass. The must-fail cases come in an order that
names the likely mistake first: re.match or re.search with no end anchor, $
letting a final line break through, re.IGNORECASE, and \\d accepting digits
from other scripts.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

MUST_PASS = ["LK-583017", "LK-000000", "LK-999999", "LK-120045", "LK-204190"]

# (text, why it must be False), most telling first.
MUST_FAIL = [
    ("LK-583017' OR 1=1--", "the reference has extra text after it, so check the whole text with re.fullmatch"),
    ("LK-5830171", "seven digits got through: the pattern must cover the whole text, so use re.fullmatch"),
    ("LK-583017\n", "a line break at the end got through: $ lets one through, and so does stripping "
     "the text first; re.fullmatch on the text as given doesn't"),
    ("lk-583017", "references use a capital LK, so don't ignore case"),
    ("Lk-583017", "references use a capital LK, so don't ignore case"),
    ("LK-٥٨٣٠١٧", "those six are Arabic-Indic digits, which \\d and .isdigit() accept in Python: "
     "write [0-9] for the digits 0 to 9"),
    ("LK-５８３０１７", "those six are full-width digits, which \\d and .isdigit() accept in Python: "
     "write [0-9] for the digits 0 to 9"),
    ("xLK-583017", "there's text before the reference: the pattern must cover the whole text"),
    (" LK-583017", "a space before the reference got through: only the reference itself is valid"),
    ("LK-583017 ", "a space after the reference got through: only the reference itself is valid"),
    ("LK-58301", "five digits got through: a reference has exactly six"),
    ("LK583017", "the hyphen is missing, so it isn't a reference"),
    ("LK-58a017", "a letter among the digits got through"),
    ("LK–583017", "that's a dash, not a hyphen, so it isn't a reference"),
    ("LK-583017LK-583017", "two references run together got through: the pattern must cover the whole text"),
    ("", "an empty text got through"),
]


def show(text):
    return repr(text)


def run():
    params = checkkit.function_params(path, "valid_ref")
    if params is None:
        return "define valid_ref with def, at the top level of main.py"
    if len(params) != 1:
        return "valid_ref should take one parameter, the text to check"
    m = checkkit.load_module(path)
    for text in MUST_PASS:
        value, _ = checkkit.call(m, "valid_ref", (text,))
        if value is None:
            return f"valid_ref({show(text)}) returned None: return True or False (is there a return line?)"
        if not isinstance(value, bool):
            return (f"valid_ref({show(text)}) returned {type(value).__name__}, not True or False: "
                    "re.fullmatch(...) is not None gives True or False")
        if value is not True:
            return f"valid_ref({show(text)}) returned False, but that's a valid reference"
    for text, why in MUST_FAIL:
        value, _ = checkkit.call(m, "valid_ref", (text,))
        if value is None or not isinstance(value, bool):
            return (f"valid_ref({show(text)}) didn't return True or False: "
                    "re.fullmatch(...) is not None gives one")
        if value is not False:
            return f"valid_ref({show(text)}) returned True, but it should be False: {why}"
    return None


msg = run()
checkkit.report([msg] if msg else [])
