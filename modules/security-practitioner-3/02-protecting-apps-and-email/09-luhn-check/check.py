"""luhn-check: looks_like_card(text) is True when the text, with its spaces
removed, is exactly 16 digits 0 to 9 that pass the Luhn check, and False
otherwise. Only spaces are removed: a hyphen or any other character means
False.

Every number here is a published test card number or one derived from one
(a digit changed, two neighbours swapped, a leading 0 added): none is a real
card. The cases that fail come first, ordered so the likely mistake is named:
length alone, doubling from the wrong end, not subtracting 9, a swap of two
neighbours, 15 or 17 digits, a hyphen, digits from another script, a letter,
other text, and an empty text. Then the valid numbers, plain and spaced.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import checkkit  # noqa: E402

path = os.path.join(os.environ["WORK_DIR"], "main.py")

ARABIC = "٤١١١ " + " ".join(["١" * 4] * 3)

MUST_FAIL = [
    ("4111111111111112", "it's 16 digits, but one digit differs from a valid number, so it fails the Luhn check: "
     "count the digits, then double every second digit from the right and add"),
    ("4111111111111117", "it passes only if the doubling starts at the last digit: start from the right, but "
     "double the second-last digit, the fourth-last and so on"),
    ("4512888888881881", "it passes only if 9 isn't subtracted: when a doubled digit is over 9, subtract 9"),
    ("5555 5555 5555 4445", "one digit differs from a valid number, so the Luhn check fails"),
    ("5555555555545444", "two neighbouring digits of a valid number are swapped, so the Luhn check fails"),
    ("4012888888881818", "two neighbouring digits of a valid number are swapped, so the Luhn check fails"),
    ("378282246310005", "it passes Luhn, but it has 15 digits, and this rule wants exactly 16"),
    ("04111111111111111", "it passes Luhn, but it has 17 digits, and this rule wants exactly 16"),
    ("4111-1111-1111-1111", "only spaces are removed here: a hyphen means it isn't a match"),
    (ARABIC, "those are Arabic-Indic digits, which .isdigit() and int() accept: check for 0 to 9 with "
     "re.fullmatch and [0-9]"),
    ("4111 1111 1111 111a", "a letter got through"),
    ("card 4111 1111 1111 1111", "there's other text with the number: the whole text, less its spaces, "
     "must be the 16 digits"),
    ("", "an empty text got through"),
    ("    ", "a text of only spaces got through"),
]

MUST_PASS = [
    ("4012888888881881", None),
    ("6011111111111117", None),
    ("5105105105105100", None),
    ("5555 5555 5555 4444", "remove the spaces first, with .replace(\" \", \"\")"),
    (" 3530 1113 3330 0000 ", "remove every space first, at the ends too"),
    ("4111  1111 1111 1111", "remove every space first, even two in a row"),
]


def run():
    params = checkkit.function_params(path, "looks_like_card")
    if params is None:
        return "define looks_like_card with def, at the top level of main.py"
    if len(params) != 1:
        return "looks_like_card should take one parameter, the text to check"
    m = checkkit.load_module(path)

    def ask(text):
        value, _ = checkkit.call(m, "looks_like_card", (text,), label=f"with {text!r}, looks_like_card")
        if value is None:
            return None, f"looks_like_card({text!r}) returned None: return True or False (is there a return line?)"
        if not isinstance(value, bool):
            return None, (f"looks_like_card({text!r}) returned {type(value).__name__}, not True or False: "
                          "a comparison such as total % 10 == 0 gives one")
        return value, None

    for text, why in MUST_FAIL:
        value, problem = ask(text)
        if problem:
            return problem
        if value:
            return f"looks_like_card({text!r}) returned True, but it should be False: {why}"
    for text, why in MUST_PASS:
        value, problem = ask(text)
        if problem:
            return problem
        if not value:
            extra = f": {why}" if why else ""
            return (f"looks_like_card({text!r}) returned False, but it's a published test number "
                    f"that passes the Luhn check{extra}")
    return None


msg = run()
checkkit.report([msg] if msg else [])
