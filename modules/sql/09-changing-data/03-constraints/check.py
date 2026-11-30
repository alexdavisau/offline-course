"""Checks the constraints lesson: script.sql is run whole on a fresh copy of the café data by
sqlcheck.main_state, then the staff table it made is tested by trying rows inside a savepoint
(each undone afterwards). The rules are judged by what they refuse, so any way of writing them
passes.

Prints one {"fail": "..."} line per problem (none means pass) and always exits 0.
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.environ["MODULE_DIR"] + "/_lib")
import sqlcheck  # noqa: E402

INSERT = "INSERT INTO staff (staff_id, name, email, hourly_rate) VALUES "

GOALS = {
    "q1": {
        "tests": [
            {
                "rows": "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table' AND lower(name) = 'staff'",
                "want": [(1,)],
                "fail": "there's no table called staff yet: CREATE TABLE staff (...)",
            },
            {
                "accepts": INSERT + "(1, 'Ben Ito', 'ben@example.com', 28.5)",
                "fail": "staff refused a good row (1, 'Ben Ito', 'ben@example.com', 28.5): check the column names and that each rule only refuses bad rows",
            },
            {
                "accepts": INSERT + "(1, 'Ben Ito', 'ben@example.com', 28.5), (2, 'Ana Costa', 'ana@example.com', 30)",
                "fail": "staff refused two staff with different emails: UNIQUE only refuses a repeated value",
            },
            {
                "rejects": INSERT + "(1, NULL, 'ben@example.com', 28.5)",
                "fail": "staff took a row with no name: every staff member must have one",
            },
            {
                "rejects": INSERT + "(1, 'Ben Ito', 'same@example.com', 28.5), (2, 'Ana Costa', 'same@example.com', 30)",
                "fail": "staff took two rows with the same email: no two staff may share one",
            },
            {
                "rejects": INSERT + "(1, 'Ben Ito', 'ben@example.com', 0)",
                "fail": "staff took an hourly_rate of 0: the rate must be more than 0, so 0 itself is refused too",
            },
            {
                "rejects": INSERT + "(1, 'Ben Ito', 'ben@example.com', -5)",
                "fail": "staff took a negative hourly_rate: the rate must be more than 0",
            },
        ]
    }
}

sqlcheck.main_state("script.sql", "cafe.sql", GOALS)
