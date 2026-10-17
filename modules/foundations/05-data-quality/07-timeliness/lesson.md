+++
key = "timeliness"
work_area = "answer"

[check]
type = "answer"
expected = "7"
match = "number"
hint = "late means the data's age minus what was promised."
+++
# Timeliness

## Concept

**Timeliness** asks: is the data recent enough for its use?

It's measured as the data's **age** against what was **promised**:

> late by = age − promise

If the age is within the promise, the data is on time, however long the load itself took.

## Example

A bike-hire app promises station availability within 5 minutes. The data on screen is 12 minutes old.

It's 12 − 5 = **7 minutes** late.

## Try it

A café table is promised to refresh every 24 hours. Its last refresh was 31 hours ago.

How many hours late is it? Type a whole number of hours.

Then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 7 (also accepted: seven, 7 hours, 7h). 31 (the age), 24 (the promise), 55 and 0 fail.
