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

# The probe rows use ids and emails no learner would type, so a good row the learner inserted
# (to try the table out) never clashes with them.
GOOD = "(91, 'Probe One', 'probe.one@example.invalid', 28.5)"

GOALS = {
    "q1": {
        "tests": [
            {
                "rows": "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table' AND lower(name) = 'staff'",
                "want": [(1,)],
                "fail": "there's no table called staff yet: CREATE TABLE staff (...)",
            },
            {
                "accepts": INSERT + GOOD,
                "fail": "staff refused a good row (staff_id, name, email and a rate above 0): check the column names "
                "and that each rule only refuses bad rows",
            },
            {
                "accepts": INSERT + GOOD + ", (92, 'Probe Two', 'probe.two@example.invalid', 30)",
                "fail": "staff refused two staff with different emails: UNIQUE only refuses a repeated value",
            },
            {
                "rejects": INSERT + "(93, NULL, 'probe.three@example.invalid', 28.5)",
                "fail": "staff took a row with no name: every staff member must have one",
            },
            {
                "rejects": INSERT
                + "(94, 'Probe Four', 'probe.same@example.invalid', 28.5), (95, 'Probe Five', 'probe.same@example.invalid', 30)",
                "fail": "staff took two rows with the same email: no two staff may share one",
            },
            {
                "rejects": INSERT + "(96, 'Probe Six', 'probe.six@example.invalid', 0)",
                "fail": "staff took an hourly_rate of 0: the rate must be more than 0, so 0 itself is refused too",
            },
            {
                "rejects": INSERT + "(97, 'Probe Seven', 'probe.seven@example.invalid', -5)",
                "fail": "staff took a negative hourly_rate: the rate must be more than 0",
            },
        ]
    }
}

sqlcheck.main_state("script.sql", "cafe.sql", GOALS)
