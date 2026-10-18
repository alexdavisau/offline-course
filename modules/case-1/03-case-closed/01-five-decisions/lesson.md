+++
key = "five-decisions"
work_area = "answer"
project = true
builds_on = ["stale-travels", "as-of", "gave-up", "wrong-clock", "the-threshold", "the-mute", "accusation", "as-of-no-sql", "gave-up-no-sql", "wrong-clock-no-sql", "the-threshold-no-sql", "the-mute-no-sql", "accusation-no-sql"]

[check]
type = "answers"

[[check.items]]
label = "Decision 1: give-ups logged quietly at INFO"
match = "regex"
expected = '(?i)\W*([1-5]\s*[-:.)]?\s*)?(control\s*)?c(\W+(?:[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,})(\W+(?:[a-z]|[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,}))*)?\W*'
hint = "read the five controls again: which one would have made this decision visible?"

[[check.items]]
label = "Decision 2: freshness measured on built_at"
match = "regex"
expected = '(?i)\W*([1-5]\s*[-:.)]?\s*)?(control\s*)?e(\W+(?:[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,})(\W+(?:[a-z]|[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,}))*)?\W*'
hint = "read the five controls again: which one would have made this decision visible?"

[[check.items]]
label = "Decision 3: timestamp removed, last good value shown"
match = "regex"
expected = '(?i)\W*([1-5]\s*[-:.)]?\s*)?(control\s*)?a(\W+(?:[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,})(\W+(?:[a-z]|[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,}))*)?\W*'
hint = "read the five controls again: which one would have made this decision visible?"

[[check.items]]
label = "Decision 4: alert threshold raised to 12"
match = "regex"
expected = '(?i)\W*([1-5]\s*[-:.)]?\s*)?(control\s*)?d(\W+(?:[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,})(\W+(?:[a-z]|[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,}))*)?\W*'
hint = "read the five controls again: which one would have made this decision visible?"

[[check.items]]
label = "Decision 5: alert muted for 72 hours"
match = "regex"
expected = '(?i)\W*([1-5]\s*[-:.)]?\s*)?(control\s*)?b(\W+(?:[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,})(\W+(?:[a-z]|[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,}))*)?\W*'
hint = "read the five controls again: which one would have made this decision visible?"
+++
# Five decisions

## Before you read on

**Don't open this lesson until you've made your accusation**, in either chapter. In a session, your facilitator reads the next section aloud.

## The reveal

**Nobody did anything wrong.**

In June, an engineer taught a job to retry and then wait for the next run, because the depot API nearly always comes back. In July, an analytics engineer pointed a freshness check at the only timestamp the table had. In September, a BI developer took the timestamp off the tile, because the operations manager asked for a cleaner screen, and made sure the tile was never blank. At the end of September, the on-call lead quietened an alert that had cried wolf 38 times. And on Wednesday night, an on-call engineer muted, for three days, an alert that had cleared itself every time before.

Five reasonable decisions. Each one made the system quieter. Together they made it silent.

The job gave up 16 times and logged each one as routine. The check passed 22 times, measuring a clock that kept ticking. The tile showed Monday under the word "today". The one alert that got through was muted after 15 minutes. And a graduate analyst, whose team took about 140 calls about late parcels in one day, asked, on Wednesday morning, "Is it live?" Nobody answered.

From Tuesday to Thursday, 752 deliveries were late. The real on-time rate was 75.5%, not 99%.

Silence is not health. The fix is to make quiet visible: "as at" times on every number, give-ups that count as failures, freshness measured by the data's own date, and mutes that expire and that someone else can see.

## Concept

This is the case's last project. There's no new idea in it. For each of the five decisions, pick the **control** that would have let it be seen: a habit or a feature that would have shown the decision to the people it affected.

## Example

A different case: a café's coffee machine started brewing weaker shots after a settings change, and nobody tasting the coffee was told. The control that would have made that decision visible: "after changing a machine's settings, taste-test it and tell the team". The decision and the control are about the same link in the chain.

## Try it

The five decisions, in the order they happened:

1. **Jun 2026, Data engineer:** `deliveries_load` retries 3 times, then gives up, logs it at `INFO` ("will try again next run") and exits cleanly.
2. **Jul 2026, Analytics engineer:** the freshness check on `ontime_daily` measures `built_at`, the time of the hourly rebuild.
3. **2 Sep 2026, BI developer, at the operations manager's request:** removed the "as at" timestamp from the tile, and made the tile show the last good value rather than go blank.
4. **30 Sep 2026, On-call lead:** raised the give-up alert's threshold from 1 to 12 give-ups in a row (2 days).
5. **Wed 21 Oct, 22:15, On-call engineer:** muted the alert for 72 hours as "flaky", 15 minutes after it fired.

The five controls:

- **A.** Show "as at" on every tile, and grey the tile out when its data is older than its schedule allows.
- **B.** Make mutes expire within hours, need a second person to agree, and stay visible on the team's board while they last.
- **C.** Log a give-up as a failure that stays open until someone closes it.
- **D.** Fix noisy alerts at their cause, and review any raised threshold after two weeks.
- **E.** Measure freshness by the newest data's own time, not by when a job last ran.

Type the letter of the matching control in each decision's box, then press **Check**. Each control is used once. Press **Reset** to clear your answers.

## Hint

Read each control and ask: which decision would this have made visible?

## Check

Answers, five boxes, each one letter, any capitals, brackets or full stop ignored, with an optional `1-`, `1:` or `1)` in front and words after it. `Control C`, `C - log it`, `C. Log a give-up as a failure` and `1-C` pass; `AB`, `A or B`, `C, A`, `C and A` and `decision A` fail. The key: 1-C, 2-E, 3-A, 4-D, 5-B.

It draws on: Stale travels downstream, all five clues, and The accusation (either chapter's versions).
