"""Checks one goal of the dq-scorecard project, named by the first argument.

scorecard.sql holds two queries, each under its "-- Question N" comment line:

- Question 1 is the scorecard, one UNION ALL query of (dimension, bad_rows) rows. Its goals are
  q1:<label> (that dimension's row, once, with the right count) and q1:shape (two columns,
  each of the five labels once, nothing else). sqlcheck's labelled-row mode grades a whole
  file, so this script cuts out the Question 1 section first (sqlcheck.sections) and hands it
  to sqlcheck.label_goal, with from_data on (a typed-in count fails) and Question 1's own
  messages for an empty section or more than one statement. A few wrong counts have their own nudge (VALUE_NUDGES), chosen by
  the learner's number, so the nudge points at the real mistake. No message prints a figure.
- Question 2 (the stretch goal, q2) is one number, graded like any project question.

Prints one {"fail": "..."} line per problem (none means the goal is met) and always exits 0.
"""

import os
import re
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

SCORECARD = "scorecard.sql"
SEED = "cafe.sql"
MARKER = re.compile(r"^\s*--\s*question\s*([12])\b", re.IGNORECASE)
NO_QUERY = 'Question 1 has no query yet: write it under the "-- Question 1" line'
MANY = 'Question 1 should be one query, but there\'s more than one under it: put UNION ALL between the SELECTs, with one ; at the very end, and check the "-- Question 2" line is still there'

# {dimension: (count, nudge)}. The counts are the rows of the address rule pack:
# completeness 14; uniqueness 7/8 (one surplus row, and one repeated key: both 1);
# validity 9, 10, 12; consistency 6, 11; timeliness 3, 7, 8 (over 90 days old) and 13 (future).
LABELS = {
    "completeness": ("1", "count the addresses whose postcode is missing"),
    "uniqueness": ("1", "count the surplus rows when a customer and a kind should be unique together"),
    "validity": ("3", "a bad row can break any one of the three tests, and each bad address counts once"),
    "consistency": ("2", "an address can break this rule two ways: its customer doesn't exist, or it's a home address in a different suburb"),
    "timeliness": ("4", "an address is out of date if it was updated more than 90 days before '2026-03-16', or after it"),
}

# {(dimension, the learner's count): nudge}, in place of the dimension's own nudge.
VALUE_NUDGES = {
    ("validity", "4"): "count only the addresses that break a validity test: the missing postcode is a completeness failure (NOT IN, NOT GLOB and NOT BETWEEN leave it out by themselves), and home, work and postal are all allowed kinds",
    ("consistency", "1"): "an address can break this rule two ways, so join the tests with OR: its customer doesn't exist, or it's a home address in a different suburb. An inner join drops the address with no customer: keep every address with LEFT JOIN",
    ("consistency", "5"): "only a home address has to match the customer's suburb: test the kind in WHERE, beside the suburb test",
    ("consistency", "6"): "only a home address has to match the customer's suburb: test the kind in WHERE, beside the suburb test, and let ON only match each address to its customer",
    ("timeliness", "3"): "an address dated in the future is also out of date",
    ("timeliness", "1"): "check the 90-day test: subtract each address's day number from the day number of '2026-03-16', both with julianday, and keep the differences over 90. An address dated after '2026-03-16' counts too",
}

QUESTION_2 = {
    "rows": [(6.7,)],
    "columns": ("the percentage",),
    "sources": (None,),
    "ordered": False,
    "too_many": "the answer is one number for the whole table: leave out GROUP BY",
    "too_few": "the answer is one row: work it out over the whole addresses table",
    "wrong_rows": "divide the addresses with no postcode by all the addresses, multiply by 100.0, and round to one decimal place",
    # A typed-in number fails: the answer must change when half the rows are gone.
    "from_data": True,
    "nudges": {
        "1": "that's a count: divide it by the number of addresses and multiply by 100.0 for a percentage",
        "6.666666666666667": "round it to one decimal place with ROUND",
        "6.67": "round it to one decimal place, not two",
        "7": "round it to one decimal place: ROUND with no places gives a whole number",
        "6": "dividing one whole number by another drops the remainder: start with 100.0",
        "0": "dividing one whole number by another drops the remainder: start with 100.0",
        "0.1": "that's a fraction of 1: multiply by 100.0 before rounding",
        "0.06666666666666667": "that's a fraction of 1: multiply by 100.0, and round to one decimal place",
        "93.3": "that's the percentage of addresses that do have a postcode: the question asks for the missing ones",
    },
}


def scorecard_goal(which):
    """The fail message for goal q1:<which> (a dimension, or "shape"), or None."""
    text, failure = sqlcheck.read_work(SCORECARD)
    if failure:
        return failure
    parts = sqlcheck.sections(text, MARKER)
    if "1" not in parts:
        return f'the "-- Question 1" line is missing from {SCORECARD}: put it back, with your query under it'
    query = parts["1"]
    if not sqlcheck.has_sql(query):
        return NO_QUERY
    seed = sqlcheck.read_seed(SEED)
    labels = dict(LABELS)
    if which in labels:
        nudge = VALUE_NUDGES.get((which, learner_count(query, which, seed)))
        if nudge:
            labels[which] = (labels[which][0], nudge)
    # from_data: each dimension's count must change when half the rows are gone (each one does:
    # 1, 1, 3, 2, 4 become 0, 0, 1, 6, 3), so a typed-in count fails.
    return sqlcheck.label_goal({"labels": labels, "from_data": True}, which, query, seed, NO_QUERY, MANY)


def learner_count(query, which, seed):
    """The learner's count on the row labelled which, as normalised text, or None."""
    failure, _, names, rows = sqlcheck.execute(sqlcheck.WHOLE, query, seed, "no query", "several queries")
    if failure or len(names) < 2:
        return None
    found = [r for r in rows if r[0] == which]
    return sqlcheck.norm(found[0][1]) if len(found) == 1 else None


def main():
    goal = sys.argv[1] if len(sys.argv) > 1 else ""
    head, _, which = goal.partition(":")
    if head == "q1" and which in ("shape", *LABELS):
        sqlcheck.finish(scorecard_goal(which))
    elif goal == "q2":
        text, failure = sqlcheck.read_work(SCORECARD)
        if text is not None:
            failure = sqlcheck.check_question("2", QUESTION_2, text, sqlcheck.read_seed(SEED), SCORECARD, "12")
        sqlcheck.finish(failure)
    else:
        sqlcheck.finish(f"unknown goal '{goal}'")


main()
