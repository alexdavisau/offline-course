"""Checks the table-aliases lesson: query.sql is one query, graded whole by sqlcheck.main_query.

The rows must be right, and both tables must have a short name. The text test looks for each
table name, straight after FROM, JOIN or a comma, followed by an alias (with or without AS): a
word that isn't a keyword. Either may be quoted ("customers", "c", `c`, [c]). A table name
followed straight by JOIN, ON, WHERE, a comma or the end has no alias. String literals ('...',
with '' for a quote inside) are blanked before the test, so a table and alias inside a string
never count, even after a comma or the word FROM in the same string ('x, customers c').

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import re
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

KEYWORDS = r"(?:as|join|inner|left|right|full|outer|cross|natural|on|using|where|group|order|limit|having|union|except|intersect)\b"


# A string literal: '...' with '' for a quote inside; an unclosed one runs to the end.
STRING = re.compile(r"'(?:[^']|'')*(?:'|$)", re.DOTALL)


def alias(table):
    """A test for `table` followed by an alias, with or without AS, outside string literals."""
    pattern = re.compile(
        rf"(?:\bfrom|\bjoin|,)\s*[\"`\[]?{table}[\"`\]]?\s+(?:as\s+)?(?!{KEYWORDS})[\"`\[]?[a-z_][a-z0-9_]*",
        re.IGNORECASE,
    )
    return lambda text: pattern.search(STRING.sub("''", text)) is not None


NO_ALIAS = "give both tables a short name: write customers AS c and addresses AS a, then use c. and a. in front of the columns"

QUESTION = {
    "rows": [("Sam Lee", "home"), ("Leo Fischer", "home"), ("Oliver Nguyen", "home")],
    "columns": ("name", "kind"),
    "sources": ("SELECT name FROM customers", "SELECT kind FROM addresses"),
    "ordered": False,
    "too_many": "the task is about addresses in Glebe: check which table's suburb you're filtering on, and that ON matches each address to its customer",
    "too_few": "keep every address whose suburb is Glebe, spelt with a capital G, and join each one to its customer",
    "wrong_rows": "match each address to its customer on the customer's key",
    "require": [(alias("customers"), NO_ALIAS), (alias("addresses"), NO_ALIAS)],
}

sqlcheck.main_query("query.sql", "cafe.sql", QUESTION)
