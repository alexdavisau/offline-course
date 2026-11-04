"""Unit tests for regexcheck.py (stdlib unittest), run by
tests/regexcheck_helper.rs."""

import json
import os
import subprocess
import sys
import tempfile
import textwrap
import unittest

import regexcheck

HERE = os.path.dirname(os.path.abspath(__file__))


class Lesson:
    """A lesson folder with cases.toml and a work folder with the learner's file."""

    def __init__(self, cases, files):
        self._tmp = tempfile.TemporaryDirectory()
        root = self._tmp.name
        self.lesson = os.path.join(root, "lesson")
        self.work = os.path.join(root, "work")
        os.makedirs(self.lesson)
        os.makedirs(self.work)
        with open(os.path.join(self.lesson, "cases.toml"), "w", encoding="utf-8") as f:
            f.write(textwrap.dedent(cases))
        for name, content in files.items():
            mode = "wb" if isinstance(content, bytes) else "w"
            kw = {} if isinstance(content, bytes) else {"encoding": "utf-8", "newline": ""}
            with open(os.path.join(self.work, name), mode, **kw) as f:
                f.write(content)

    def run(self, goal=None):
        return regexcheck.run(self.lesson, self.work, goal)

    def close(self):
        self._tmp.cleanup()


WHOLE = """
mode = "whole"

[[match]]
text = "AB-1234"

[[match]]
text = "ZQ-0007"

[[reject]]
text = "AB-12345"
why = "five digits"

[[reject]]
text = "ab-1234"
"""


class Base(unittest.TestCase):
    def check(self, cases, pattern, goal=None, file="pattern.txt"):
        files = {} if pattern is None else {file: pattern}
        lesson = Lesson(cases, files)
        try:
            return lesson.run(goal)
        finally:
            lesson.close()


class ReadingPatternFile(Base):
    def test_passes_with_the_right_pattern(self):
        self.assertEqual(self.check(WHOLE, "[A-Z][A-Z]-[0-9][0-9][0-9][0-9]\n"), [])

    def test_comments_and_blank_lines_are_ignored(self):
        text = "# a note\n\n   # an indented note\n[A-Z][A-Z]-[0-9][0-9][0-9][0-9]\n\n# after\n"
        self.assertEqual(self.check(WHOLE, text), [])

    def test_ends_are_trimmed(self):
        self.assertEqual(self.check(WHOLE, "  \t[A-Z][A-Z]-[0-9][0-9][0-9][0-9]   \n"), [])

    def test_only_spaces_and_tabs_are_trimmed(self):
        # A no-break space pasted from a web page stays part of the pattern,
        # so no note says a blank was trimmed.
        for end in ["\u00a0", "\u2028", "\x0c"]:
            with self.subTest(end=repr(end)):
                fails = self.check(WHOLE, "[A-Z][A-Z]-[0-9][0-9][0-9][0-9]" + end + "\n")
                self.assertEqual(len(fails), 2)
                self.assertFalse(any("trimmed" in f for f in fails))

    def test_crlf_and_bom(self):
        text = "\ufeff# note\r\n[A-Z][A-Z]-[0-9][0-9][0-9][0-9]\r\n"
        self.assertEqual(self.check(WHOLE, text), [])

    def test_no_pattern(self):
        for text in ["", "# only a note\n", "\n\n   \n", "#AB-1234\n"]:
            with self.subTest(text=text):
                self.assertEqual(
                    self.check(WHOLE, text),
                    ["pattern.txt has no pattern yet: write it on a line that doesn't start with #"],
                )

    def test_two_lines(self):
        self.assertEqual(
            self.check(WHOLE, "AB-1234\n# note\nZQ-0007\n"),
            ["pattern.txt should hold one pattern; it has 2 lines that aren't comments"],
        )

    def test_missing_file(self):
        self.assertEqual(
            self.check(WHOLE, None),
            ["pattern.txt isn't in your work folder: press Reset to get it back"],
        )

    def test_not_utf8(self):
        self.assertEqual(
            self.check(WHOLE, b"\xff\xfe[A-Z]\n"),
            ["pattern.txt isn't plain UTF-8 text: press Reset and write it again"],
        )

    def test_only_line_breaks_split_lines(self):
        # A form feed or U+2028 inside the line is part of the pattern, not a
        # second line: it fails as a pattern, it isn't "2 lines".
        for sep in ["\x0c", "\u2028", "\x1e"]:
            with self.subTest(sep=repr(sep)):
                fails = self.check(WHOLE, "[A-Z][A-Z]" + sep + "-[0-9]\n")
                self.assertEqual(len(fails), 2)
                self.assertNotIn("lines that aren't comments", fails[0])

    def test_trimmed_space_after_a_backslash(self):
        fails = self.check(WHOLE, "[A-Z][A-Z]-[0-9][0-9][0-9][0-9]\\ \n")
        self.assertEqual(
            fails,
            [
                "pattern.txt isn't a valid pattern: bad escape (end of pattern) at position 31: "
                "blanks at the start and end of the line are trimmed: write a space there as [ ] or a tab as \\t"
            ],
        )
        # An escaped backslash at the end is fine, and gets no such note.
        cases = '[[match]]\ntext = "a\\\\"\n'
        self.assertEqual(self.check(cases, "a\\\\"), [])
        fails = self.check(WHOLE, "(AB\\\\")
        self.assertEqual(len(fails), 1)
        self.assertNotIn("trimmed", fails[0])

    def test_lone_backslash_without_a_trailing_space(self):
        # Typed with nothing after it, a lone backslash gets Python's message
        # alone: no space was trimmed.
        for text in ["abc\\", "abc\\\n", "abc\\\r\n"]:
            with self.subTest(text=repr(text)):
                self.assertEqual(
                    self.check(WHOLE, text),
                    ["pattern.txt isn't a valid pattern: bad escape (end of pattern) at position 3"],
                )
        # A tab after it is trimmed too, so the note comes back.
        fails = self.check(WHOLE, "abc\\\t\n")
        self.assertEqual(len(fails), 1)
        self.assertIn("blanks at the start and end of the line are trimmed: write a space there as [ ] or a tab as \\t", fails[0])

    def test_trimmed_space_noted_after_the_failures(self):
        cases = 'mode = "find"\n[[reject]]\ntext = "GETTER /"\nwhy = "a longer word"\n'
        self.assertEqual(
            self.check(cases, "^GET \n"),
            [
                'your pattern matches "GETTER /", which it shouldn\'t: a longer word',
                "pattern.txt: blanks at the start and end of the line are trimmed: write a space there as [ ] or a tab as \\t",
            ],
        )
        # Passing work, or a line with nothing trimmed, gets no note.
        self.assertEqual(self.check(cases, "  ^GET[ ]\n"), [])
        self.assertEqual(self.check(cases, "^GET[ ]  \n"), [])
        self.assertEqual(len(self.check(cases, "^GET\n")), 1)

    def test_trimmed_leading_space_noted(self):
        cases = 'mode = "find"\n[[reject]]\ntext = "BIGET /"\n'
        self.assertEqual(
            self.check(cases, " GET\n"),
            [
                'your pattern matches "BIGET /", which it shouldn\'t',
                "pattern.txt: blanks at the start and end of the line are trimmed: write a space there as [ ] "
                "or a tab as \\t",
            ],
        )
        # A lone backslash at the end with only a leading blank gets
        # Python's message alone.
        fails = self.check(cases, " GET\\\n")
        self.assertEqual(fails, ["pattern.txt isn't a valid pattern: bad escape (end of pattern) at position 3"])

    def test_other_file_name(self):
        cases = 'file = "codes.txt"\n' + WHOLE.replace('mode = "whole"', "")
        self.assertEqual(self.check(cases, "[A-Z][A-Z]-[0-9]{4}", file="codes.txt"), [])
        self.assertEqual(
            self.check(cases, "", file="codes.txt"),
            ["codes.txt has no pattern yet: write it on a line that doesn't start with #"],
        )


class CompileErrors(Base):
    def test_message_is_pythons_without_the_pattern(self):
        self.assertEqual(
            self.check(WHOLE, "(AB-[0-9]"),
            ["pattern.txt isn't a valid pattern: missing ), unterminated subpattern at position 0"],
        )

    def test_unterminated_class(self):
        fails = self.check(WHOLE, "AB-[0-9")
        self.assertEqual(len(fails), 1)
        self.assertTrue(fails[0].startswith("pattern.txt isn't a valid pattern: unterminated character set"))
        self.assertNotIn("AB-[0-9", fails[0])

    def test_flag_not_at_the_start(self):
        fails = self.check(WHOLE, "AB(?i)-1234")
        self.assertEqual(len(fails), 1)
        self.assertIn("isn't a valid pattern: global flags not at the start", fails[0])

    def test_another_tools_named_group(self):
        self.assertEqual(
            self.check(WHOLE, r"(?<code>AB)-1234"),
            [
                "pattern.txt isn't a valid pattern: unknown extension ?<c at position 1: "
                "Python writes a named group as (?P<name>…)"
            ],
        )
        # A look-behind is Python's own: a broken one gets no note.
        for pattern in (r"(?<=AB", r"(?<!AB"):
            fails = self.check(WHOLE, pattern)
            self.assertEqual(len(fails), 1)
            self.assertNotIn("named group", fails[0])

    def test_nothing_to_repeat(self):
        fails = self.check(WHOLE, "*AB")
        self.assertEqual(fails, ["pattern.txt isn't a valid pattern: nothing to repeat at position 0"])


class Whole(Base):
    def test_fullmatch_not_search(self):
        fails = self.check(WHOLE, "[A-Z][A-Z]-[0-9][0-9][0-9]")
        self.assertEqual(
            fails,
            [
                'your pattern doesn\'t match "AB-1234", which it should',
                'your pattern doesn\'t match "ZQ-0007", which it should',
            ],
        )

    def test_reject_with_why(self):
        fails = self.check(WHOLE, "[A-Z][A-Z]-[0-9]*")
        self.assertEqual(fails, ['your pattern matches "AB-12345", which it shouldn\'t: five digits'])

    def test_reject_without_why(self):
        fails = self.check(WHOLE, "[A-Za-z][A-Za-z]-[0-9][0-9][0-9][0-9]")
        self.assertEqual(fails, ['your pattern matches "ab-1234", which it shouldn\'t'])

    def test_alternation_is_whole(self):
        cases = '[[match]]\ntext = "ab"\n[[reject]]\ntext = "a"\n'
        self.assertEqual(self.check(cases, "a|ab"), ['your pattern matches "a", which it shouldn\'t'])

    def test_no_flags_added(self):
        cases = '[[match]]\ntext = "Cold"\n[[reject]]\ntext = "cold\\n"\n'
        self.assertEqual(self.check(cases, "(?i)cold"), [])
        self.assertEqual(self.check(cases, "cold"), ['your pattern doesn\'t match "Cold", which it should'])

    def test_whole_is_the_default_mode(self):
        cases = '[[match]]\ntext = "x"\n'
        self.assertEqual(self.check(cases, "x"), [])
        self.assertEqual(self.check(cases, "."), [])
        self.assertEqual(len(self.check(cases, "xx")), 1)


class FailCapAndHidden(Base):
    CASES = """
    [[match]]
    text = "h1"
    hidden = true

    [[match]]
    text = "v1"

    [[reject]]
    text = "h2"
    hidden = true
    why = "a hidden edge"

    [[match]]
    text = "v2"

    [[match]]
    text = "v3"

    [[match]]
    text = "v4"
    """

    def test_three_failures_at_most_visible_first(self):
        fails = self.check(self.CASES, "zz")
        self.assertEqual(
            fails,
            [
                'your pattern doesn\'t match "v1", which it should',
                'your pattern doesn\'t match "v2", which it should',
                'your pattern doesn\'t match "v3", which it should',
            ],
        )

    def test_hidden_samples_are_named(self):
        fails = self.check(self.CASES, "[a-z][0-9]")
        self.assertEqual(fails, ['your pattern matches "h2", which it shouldn\'t: a hidden edge'])
        fails = self.check(self.CASES, "v[0-9]")
        self.assertEqual(fails, ['your pattern doesn\'t match "h1", which it should'])

    def test_why_on_a_match(self):
        cases = '[[match]]\ntext = "a b"\nwhy = "the space is part of it"\n'
        self.assertEqual(
            self.check(cases, "ab"),
            ['your pattern doesn\'t match "a b", which it should: the space is part of it'],
        )

    def test_tabs_and_quotes_shown(self):
        cases = '[[match]]\ntext = "a\\tb"\n[[match]]\ntext = \'say "hi"\'\n'
        self.assertEqual(
            self.check(cases, "zzz"),
            [
                'your pattern doesn\'t match "a\\tb", which it should',
                'your pattern doesn\'t match "say \\"hi\\"", which it should',
            ],
        )


class Goals(Base):
    CASES = """
    [[match]]
    text = "AB-1234"
    goal = "valid codes match"

    [[reject]]
    text = "ab-1234"
    goal = "lower case rejected"

    [[reject]]
    text = "Ab-1234"
    goal = "lower case rejected"
    hidden = true
    """

    def test_only_the_goals_samples(self):
        pattern = "[A-Za-z][A-Za-z]-[0-9][0-9][0-9][0-9]"
        self.assertEqual(self.check(self.CASES, pattern, goal="valid codes match"), [])
        self.assertEqual(
            self.check(self.CASES, pattern, goal="lower case rejected"),
            [
                'your pattern matches "ab-1234", which it shouldn\'t',
                'your pattern matches "Ab-1234", which it shouldn\'t',
            ],
        )

    def test_a_sample_without_a_goal_is_the_authors(self):
        # Filtered out of every goal, it would never be tried: stop instead.
        cases = self.CASES + '\n[[reject]]\ntext = "AB-12345"\nhidden = true\n'
        for goal in ["valid codes match", "lower case rejected"]:
            with self.subTest(goal=goal):
                with self.assertRaisesRegex(regexcheck.AuthorError, "AB-12345.*has no goal"):
                    self.check(cases, "x", goal=goal)

    def test_no_goal_runs_everything(self):
        self.assertEqual(len(self.check(self.CASES, "[a-zA-Z]+-[0-9]+")), 2)

    def test_unknown_goal_is_the_authors(self):
        with self.assertRaises(regexcheck.AuthorError):
            self.check(self.CASES, "x", goal="no such goal")

    def test_pattern_problems_reported_for_every_goal(self):
        self.assertEqual(
            self.check(self.CASES, "", goal="lower case rejected"),
            ["pattern.txt has no pattern yet: write it on a line that doesn't start with #"],
        )


class Find(Base):
    CASES = """
    mode = "find"

    [[match]]
    text = "user root logged in"

    [[reject]]
    text = "chroot jail"
    why = "root is part of a longer word"
    """

    def test_search_anywhere(self):
        self.assertEqual(self.check(self.CASES, r"\broot\b"), [])

    def test_reject(self):
        self.assertEqual(
            self.check(self.CASES, "root"),
            ['your pattern matches "chroot jail", which it shouldn\'t: root is part of a longer word'],
        )

    def test_no_match(self):
        self.assertEqual(
            self.check(self.CASES, "^root"),
            ['your pattern doesn\'t match "user root logged in", which it should'],
        )


class EmptyMatch(Base):
    CASES = """
    mode = "find"

    [[match]]
    text = "order 42"

    [[reject]]
    text = "no digits"
    """

    def test_empty_match_on_a_reject_says_so(self):
        self.assertEqual(
            self.check(self.CASES, "[0-9]*"),
            [
                'your pattern matches "no digits", which it shouldn\'t (it matches an empty piece '
                "of the text: something in it can match nothing)"
            ],
        )

    def test_note_comes_after_the_why(self):
        cases = self.CASES + 'why = "it has no digits"\n'
        self.assertEqual(
            self.check(cases, "x?"),
            [
                'your pattern matches "no digits", which it shouldn\'t: it has no digits (it matches an '
                "empty piece of the text: something in it can match nothing)"
            ],
        )

    def test_real_match_gets_no_note(self):
        self.assertEqual(
            self.check(self.CASES, "[a-z]"),
            ['your pattern matches "no digits", which it shouldn\'t'],
        )


class First(Base):
    CASES = """
    mode = "first"

    [[match]]
    text = 'name="Ana" depot="SYD"'
    want = '"Ana"'

    [[reject]]
    text = "no quotes here"
    """

    def test_lazy_and_negated_both_pass(self):
        self.assertEqual(self.check(self.CASES, '".*?"'), [])
        self.assertEqual(self.check(self.CASES, '"[^"]*"'), [])

    def test_greedy_fails_with_both_texts(self):
        self.assertEqual(
            self.check(self.CASES, '".*"'),
            ['in "name=\\"Ana\\" depot=\\"SYD\\"" your pattern\'s first match is '
             '"\\"Ana\\" depot=\\"SYD\\""; it should be "\\"Ana\\""'],
        )

    def test_reject_means_no_match(self):
        self.assertEqual(
            self.check(self.CASES, "[a-z]+"),
            [
                'in "name=\\"Ana\\" depot=\\"SYD\\"" your pattern\'s first match is "name"; '
                'it should be "\\"Ana\\""',
                'your pattern matches "no quotes here", which it shouldn\'t',
            ],
        )

    def test_no_match(self):
        self.assertEqual(
            self.check(self.CASES, "'[^']*'"),
            ['your pattern doesn\'t match "name=\\"Ana\\" depot=\\"SYD\\"", which it should'],
        )


class Findall(Base):
    CASES = """
    mode = "findall"

    [[match]]
    text = "GET /files/a.pdf POST /files/b.csv"
    want = ["a.pdf", "b.csv"]

    [[match]]
    text = "GET /files/c.txt"
    want = ["c.txt"]

    [[reject]]
    text = "nothing to see"
    """

    def test_one_group(self):
        self.assertEqual(self.check(self.CASES, r"/files/(\S+)"), [])
        self.assertEqual(self.check(self.CASES, r"(?:GET|POST) /files/(\S+)"), [])

    def test_wrong_list(self):
        self.assertEqual(
            self.check(self.CASES, r"/files/\S+")[0],
            'in "GET /files/a.pdf POST /files/b.csv" findall gives ["/files/a.pdf", "/files/b.csv"]; '
            'it should be ["a.pdf", "b.csv"]',
        )

    def test_pairs_get_the_tail(self):
        fails = self.check(self.CASES, r"(GET|POST) /files/(\S+)")
        self.assertEqual(
            fails[0],
            'in "GET /files/a.pdf POST /files/b.csv" findall gives [["GET", "a.pdf"], ["POST", "b.csv"]]; '
            'it should be ["a.pdf", "b.csv"] (your pattern has 2 capturing groups, so findall gives pairs: '
            "keep one capturing group and make the others non-capturing with (?:…))",
        )

    def test_three_groups_and_the_note_after_the_why(self):
        cases = 'mode = "findall"\n[[match]]\ntext = "GET /a 200"\nwant = ["200"]\nwhy = "the status"\n'
        self.assertEqual(
            self.check(cases, r"(\w+) (\S+) (\d+)"),
            [
                'in "GET /a 200" findall gives [["GET", "/a", "200"]]; it should be ["200"]: the status '
                "(your pattern has 3 capturing groups, so findall gives groups of 3: keep one capturing group "
                "and make the others non-capturing with (?:…))"
            ],
        )

    def test_tuples_compare_as_lists(self):
        cases = 'mode = "findall"\n[[match]]\ntext = "a=1 b=2"\nwant = [["a", "1"], ["b", "2"]]\n'
        self.assertEqual(self.check(cases, r"(\w)=(\d)"), [])

    def test_tuples_shown_as_lists_like_want(self):
        cases = 'mode = "findall"\n[[match]]\ntext = "a=1"\nwant = [["a", "2"]]\n'
        self.assertEqual(
            self.check(cases, r"(\w)=(\d)"),
            ['in "a=1" findall gives [["a", "1"]]; it should be [["a", "2"]]'],
        )

    def test_reject(self):
        self.assertEqual(
            self.check(self.CASES, r"(\S+)"),
            [
                'in "GET /files/a.pdf POST /files/b.csv" findall gives ["GET", "/files/a.pdf", "POST", '
                '"/files/b.csv"]; it should be ["a.pdf", "b.csv"]',
                'in "GET /files/c.txt" findall gives ["GET", "/files/c.txt"]; it should be ["c.txt"]',
                'your pattern matches "nothing to see", which it shouldn\'t',
            ],
        )


class Groups(Base):
    NAMED = """
    mode = "groups"

    [[match]]
    text = "Failed password for invalid user admin from 203.0.113.45 port 52114 ssh2"
    want = { user = "admin", ip = "203.0.113.45" }

    [[reject]]
    text = "Connection closed by 192.0.2.7 port 40022"
    """

    GOOD = r"for (?:invalid user )?(?P<user>\S+) from (?P<ip>[0-9.]+)"

    def test_named_groups_extra_groups_fine(self):
        self.assertEqual(self.check(self.NAMED, self.GOOD), [])
        self.assertEqual(self.check(self.NAMED, r"(Failed) password " + self.GOOD + r" port (?P<port>\d+)"), [])

    def test_missing_name(self):
        self.assertEqual(
            self.check(self.NAMED, r"for (?:invalid user )?(?P<name>\S+) from (?P<ip>[0-9.]+)"),
            ['your pattern has no group named "user": write it as (?P<user>…)'],
        )

    def test_missing_name_said_once(self):
        cases = self.NAMED + """
    [[match]]
    text = "Accepted publickey for tellery from 198.51.100.20 port 50022 ssh2"
    want = { user = "tellery", ip = "198.51.100.20" }
    why = "a why that would make each message different"
    """
        self.assertEqual(
            self.check(cases, r"for (?:invalid user )?(\S+) from (\S+)"),
            ['your pattern has no group named "user": write it as (?P<user>…)'],
        )

    def test_wrong_value(self):
        self.assertEqual(
            self.check(self.NAMED, r"for (?P<user>\S+) .* from (?P<ip>[0-9.]+)"),
            [
                'in "Failed password for invalid user admin from 203.0.113.45 port 52114 ssh2" '
                'the group "user" is "invalid"; it should be "admin"'
            ],
        )

    def test_group_matched_nothing(self):
        self.assertEqual(
            self.check(self.NAMED, r"for (?:invalid user )?(?P<user>\S+) from (?P<ip>[0-9.]+)?"),
            [],
        )
        fails = self.check(self.NAMED, r"for (?:invalid user )?(?P<user>\S+) from (?P<ip>x)?")
        self.assertEqual(
            fails,
            [
                'in "Failed password for invalid user admin from 203.0.113.45 port 52114 ssh2" '
                'the group "ip" matched nothing; it should be "203.0.113.45"'
            ],
        )

    def test_reject_means_no_match(self):
        self.assertEqual(
            self.check(self.NAMED, r"(?P<user>)(?P<ip>[0-9.]+)")[-1],
            'your pattern matches "Connection closed by 192.0.2.7 port 40022", which it shouldn\'t',
        )

    def test_numbered_list(self):
        cases = 'mode = "groups"\n[[match]]\ntext = "09:30"\nwant = ["09", "30", false]\n'
        self.assertEqual(self.check(cases, r"(\d\d):(\d\d)(?::(\d\d))?"), [])
        self.assertEqual(
            self.check(cases, r"(\d\d):(\d\d)"),
            ['your pattern has 2 capturing groups; "09:30" needs 3'],
        )
        self.assertEqual(
            self.check(cases, r"\d\d:(\d\d)"),
            ['your pattern has 1 capturing group; "09:30" needs 3'],
        )
        self.assertEqual(
            self.check(cases, r"(\d\d):(\d)(\d)?"),
            ['in "09:30" group 2 is "3"; it should be "30"'],
        )
        self.assertEqual(
            self.check(cases, r"(\d\d):(\d\d)()"),
            ['in "09:30" group 3 is ""; it should match nothing'],
        )


class Sub(Base):
    CASES = """
    mode = "sub"
    file = "rule.txt"

    [[match]]
    text = "card 1234 5678 9012 4821 paid"
    want = "card **** **** **** 4821 paid"

    [[match]]
    text = "no card here"
    want = "no card here"
    """

    def test_one_rule(self):
        rule = r"[0-9]{4} [0-9]{4} [0-9]{4} ([0-9]{4}) -> **** **** **** \1"
        self.assertEqual(self.check(self.CASES, rule, file="rule.txt"), [])

    def test_named_reference_and_comments(self):
        rule = "# mask\n" + r"\d{4} \d{4} \d{4} (?P<last>\d{4}) -> **** **** **** \g<last>" + "\n"
        self.assertEqual(self.check(self.CASES, rule, file="rule.txt"), [])

    def test_wrong_result(self):
        rule = r"[0-9]{4} -> ****"
        self.assertEqual(
            self.check(self.CASES, rule, file="rule.txt"),
            ['"card 1234 5678 9012 4821 paid" becomes "card **** **** **** **** paid"; '
             'it should be "card **** **** **** 4821 paid"'],
        )

    def test_split_at_the_first_arrow_and_empty_replacement(self):
        cases = 'mode = "sub"\nfile = "rule.txt"\n[[match]]\ntext = "a -> b"\nwant = "a  b"\n'
        self.assertEqual(self.check(cases, "-> -> ", file="rule.txt"), [])
        cases = 'mode = "sub"\nfile = "rule.txt"\n[[match]]\ntext = "x1y"\nwant = "xy"\n'
        self.assertEqual(self.check(cases, "[0-9] ->", file="rule.txt"), [])
        self.assertEqual(self.check(cases, "[0-9] -> ", file="rule.txt"), [])

    def test_rule_problems(self):
        self.assertEqual(
            self.check(self.CASES, " -> ****", file="rule.txt"),
            ['rule.txt has no pattern before " -> "'],
        )
        self.assertEqual(
            self.check(self.CASES, "1234", file="rule.txt"),
            ['rule.txt has no " -> ": write PATTERN -> REPLACEMENT'],
        )
        self.assertEqual(
            self.check(self.CASES, "# nothing\n", file="rule.txt"),
            ["rule.txt has no rule yet: write PATTERN -> REPLACEMENT on a line that doesn't start with #"],
        )
        self.assertEqual(
            self.check(self.CASES, "a -> b\nc -> d\n", file="rule.txt"),
            ["rule.txt should hold one rule; it has 2 lines that aren't comments"],
        )
        self.assertEqual(
            self.check(self.CASES, "(a -> b", file="rule.txt"),
            ["rule.txt isn't a valid pattern: missing ), unterminated subpattern at position 0"],
        )
        fails = self.check(self.CASES, r"([0-9]{4}) -> \2", file="rule.txt")
        self.assertEqual(len(fails), 1)
        self.assertTrue(fails[0].startswith("rule.txt has a replacement that isn't valid: invalid group reference 2"))

    def test_trimmed_blanks_noted_in_a_rule(self):
        note = (
            "rule.txt: blanks at the start and end of each line are trimmed, so a replacement can't end"
            " in a space (a pattern can write one there as [ ])"
        )
        # A replacement that ended in a space has lost it.
        fails = self.check(self.CASES, "[0-9]{4} (?=[0-9]{4}) -> **** \n", file="rule.txt")
        self.assertEqual(fails[-1], note)
        self.assertEqual(len(fails), 2)
        # So has a pattern that started with one.
        fails = self.check(self.CASES, " [0-9]{4} -> x", file="rule.txt")
        self.assertEqual(fails[-1], note)
        # Blanks after a bare " ->" are the usual empty replacement: no note.
        cases = 'mode = "sub"\nfile = "rule.txt"\n[[match]]\ntext = "x1y"\nwant = "x"\n'
        self.assertNotIn(note, self.check(cases, "[0-9] -> ", file="rule.txt"))
        # Passing work gets no note.
        rule = r"[0-9]{4} [0-9]{4} [0-9]{4} ([0-9]{4}) -> **** **** **** \1  "
        self.assertEqual(self.check(self.CASES, rule, file="rule.txt"), [])

    def test_several_rules_in_order(self):
        cases = """
        mode = "sub"
        file = "rules.txt"

        [[match]]
        text = "(02) 5550-1234"
        want = "+61255501234"

        [[match]]
        text = "+61491570156"
        want = "+61491570156"
        """
        rules = "[ ()-] -> \n" + "^0 -> +61\n"
        self.assertEqual(self.check(cases, rules, file="rules.txt"), [])
        self.assertEqual(
            self.check(cases, "^0 -> +61\n[ ()-] -> \n", file="rules.txt"),
            ['"(02) 5550-1234" becomes "0255501234"; it should be "+61255501234"'],
        )
        self.assertEqual(
            self.check(cases, "[ ()-] -> \n(0 -> +61\n", file="rules.txt"),
            ["rules.txt rule 2 isn't a valid pattern: missing ), unterminated subpattern at position 0"],
        )


class AuthorErrors(Base):
    def assert_author(self, cases, pattern="x"):
        with self.assertRaises(regexcheck.AuthorError):
            self.check(cases, pattern)

    def test_bad_cases(self):
        self.assert_author('mode = "fullmatch"\n[[match]]\ntext = "x"\n')
        self.assert_author('[[match]]\ntxt = "x"\n')
        self.assert_author("[[match]]\nhidden = true\n")
        self.assert_author('colour = "red"\n[[match]]\ntext = "x"\n')
        self.assert_author('mode = "whole"\n')
        self.assert_author('mode = "first"\n[[match]]\ntext = "x"\n')
        self.assert_author('[[match]]\ntext = "x"\nwant = "x"\n')
        self.assert_author('mode = "sub"\n[[reject]]\ntext = "x"\n')
        self.assert_author('mode = "findall"\n[[match]]\ntext = "x"\nwant = "x"\n')
        self.assert_author('[[match]]\ntext = "%s"\n' % ("x" * 121))
        self.assert_author('[[match]]\ntext = "x"\nhidden = "yes"\n')
        self.assert_author("this isn't toml")

    def test_missing_cases_file(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaises(regexcheck.AuthorError):
                regexcheck.run(d, d)


class Script(unittest.TestCase):
    """The script as the check runs it: fail lines on stdout, exit 0; an
    author's mistake exits non-zero."""

    def run_script(self, cases, pattern, *args):
        lesson = Lesson(cases, {"pattern.txt": pattern})
        try:
            env = {"LESSON_DIR": lesson.lesson, "WORK_DIR": lesson.work, "PATH": os.environ.get("PATH", "")}
            return subprocess.run(
                [sys.executable, "-I", os.path.join(HERE, "regexcheck.py"), *args],
                cwd=lesson.work,
                env=env,
                capture_output=True,
                text=True,
            )
        finally:
            lesson.close()

    def test_fail_lines_are_json(self):
        out = self.run_script(WHOLE, "[A-Z][A-Z]-[0-9]*\n")
        self.assertEqual(out.returncode, 0, out.stderr)
        lines = out.stdout.splitlines()
        self.assertEqual(
            [json.loads(line) for line in lines],
            [{"fail": 'your pattern matches "AB-12345", which it shouldn\'t: five digits'}],
        )
        self.assertTrue(lines[0].startswith('{"fail": "'))

    def test_pass_prints_nothing(self):
        out = self.run_script(WHOLE, "[A-Z][A-Z]-[0-9][0-9][0-9][0-9]\n")
        self.assertEqual((out.returncode, out.stdout), (0, ""))

    def test_goal_argument(self):
        cases = '[[match]]\ntext = "a"\ngoal = "g one"\n[[match]]\ntext = "b"\ngoal = "g two"\n'
        out = self.run_script(cases, "a\n", "g one")
        self.assertEqual((out.returncode, out.stdout), (0, ""))
        out = self.run_script(cases, "a\n", "g two")
        self.assertEqual(out.returncode, 0)
        self.assertIn("doesn't match", out.stdout)

    def test_author_error_crashes(self):
        out = self.run_script('mode = "nope"\n[[match]]\ntext = "a"\n', "a\n")
        self.assertNotEqual(out.returncode, 0)
        self.assertEqual(out.stdout, "")
        self.assertIn("regexcheck: cases.toml mode", out.stderr.splitlines()[-1])


if __name__ == "__main__":
    unittest.main()
