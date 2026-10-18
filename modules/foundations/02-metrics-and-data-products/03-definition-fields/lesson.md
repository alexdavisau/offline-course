+++
key = "definition-fields"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)(the\s+)?owner(\s+(line|field|part))?\s*(:|\(\s*(blank|empty|missing)\s*\)|(is|was)\s+(missing|blank|empty|left\s+blank))?'''
match = "regex"
hint = "who would you ask if the number looked wrong?"
+++
# The parts of a definition

## Concept

A definition people can use has **five parts**:

| Part | What it says |
|---|---|
| **Name** | what the metric is called |
| **Formula** | what is counted or added up, and any filter (in an Alation data product, a metric's formula is its *expression*) |
| **Source** | where the data comes from: which table |
| **Period** | the time window, such as a week or a calendar month |
| **Owner** | the named person who answers questions about it: a person, not a team or an inbox |

A definition missing any part gets filled in differently by different people, and then you're back to two numbers under one name.

## Example

A gym's draft definition:

- **Name:** Late cancellations
- **Formula:** bookings cancelled less than 2 hours before the class
- **Source:** `bookings`
- **Period:**
- **Owner:** Kim Park, fitness manager

The period line is empty. One person counts a week, another a month, and their numbers never agree. **Period** is the missing part.

## Try it

The café's draft definition:

- **Name:** Average order value
- **Formula:** total sales divided by the number of orders
- **Source:** `orders`
- **Period:** calendar month
- **Owner:**

Which part is missing? Type its name.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be owner (also accepted: the owner, owner line, owner field, "Owner:", owner is missing, owner (blank)). Formula, source, period and name fail.
