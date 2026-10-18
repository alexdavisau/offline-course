+++
key = "five-decisions"
work_area = "answer"
project = true
builds_on = ["reading-lineage", "upstream", "fresh-but-frozen", "counted-twice", "empty-inbox", "who-was-told", "accusation", "upstream-no-sql", "fresh-but-frozen-no-sql", "counted-twice-no-sql", "empty-inbox-no-sql", "who-was-told-no-sql", "accusation-no-sql"]

[check]
type = "answers"

[[check.items]]
label = "Decision 1: monitor alerts sent to the project inbox"
match = "regex"
expected = '(?i)\W*([1-5]\s*[-:.)]?\s*)?(control\s*)?b(\W+(?:[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,})(\W+(?:[a-z]|[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,}))*)?\W*'
hint = "read the five controls again: which one would have shown this decision to the people it affected?"

[[check.items]]
label = "Decision 2: table deprecated, kept refreshing, status left unmaintained"
match = "regex"
expected = '(?i)\W*([1-5]\s*[-:.)]?\s*)?(control\s*)?e(\W+(?:[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,})(\W+(?:[a-z]|[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,}))*)?\W*'
hint = "read the five controls again: which one would have shown this decision to the people it affected?"

[[check.items]]
label = "Decision 3: postal addresses added to addresses"
match = "regex"
expected = '(?i)\W*([1-5]\s*[-:.)]?\s*)?(control\s*)?c(\W+(?:[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,})(\W+(?:[a-z]|[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,}))*)?\W*'
hint = "read the five controls again: which one would have shown this decision to the people it affected?"

[[check.items]]
label = "Decision 4: same query reused each month"
match = "regex"
expected = '(?i)\W*([1-5]\s*[-:.)]?\s*)?(control\s*)?d(\W+(?:[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,})(\W+(?:[a-z]|[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,}))*)?\W*'
hint = "read the five controls again: which one would have shown this decision to the people it affected?"

[[check.items]]
label = "Decision 5: slide owner not subscribed"
match = "regex"
expected = '(?i)\W*([1-5]\s*[-:.)]?\s*)?(control\s*)?a(\W+(?:[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,})(\W+(?:[a-z]|[a-np-z][a-z]|o[a-qs-z]|[b-z][a-z]{2}|a[a-mo-z][a-z]|an[a-ce-z]|[a-z]{4,}))*)?\W*'
hint = "read the five controls again: which one would have shown this decision to the people it affected?"
+++
# Five decisions

## Before you read on

**Don't open this lesson until you've made your accusation**, in either chapter. In a session, your facilitator reads the next section aloud.

## The reveal

**Nobody did anything wrong.**

In February, a project manager pointed a new monitor at the project's inbox, because that's where the project team worked. In March, an engineer retired the old customer table but kept it running, so that hardship letters kept going out. In July, the billing team put postal addresses next to supply addresses, and said so twice. Every month, an analyst refreshed the board pack the way it had been reviewed and approved. And the pack's owner never subscribed to tables they didn't own, because nobody does.

Five reasonable decisions. Each was announced somewhere. None of them could see the others.

The monitor saw the problem on its first night, 2 July, and said so 103 times, to an inbox nobody had opened since May. A junior analyst saw it on 18 September and asked politely, on a page nobody was watching. And a number that was inflated every month from July, and by October was out by more than half, went to the board four times.

The fix isn't finding someone to blame. It's making decisions visible to each other: lineage that shows a deprecated badge where the table is used, alerts routed to people rather than projects, and change notices that follow lineage to the people downstream.

## Concept

This is the case's last project. There's no new idea in it. For each of the five decisions, pick the **control** that would have let it be seen: a habit or a feature that would have shown the decision to the people it affected.

## Example

A different case: a café owner switched suppliers and didn't tell the kitchen, so the menu listed a dish the kitchen could no longer make. The control that would have made that decision visible: "before changing a supplier, tell everyone whose work depends on it". The decision and the control are about the same link in the chain.

## Try it

The five decisions, in the order they happened:

1. **Feb 2026, CRM migration project manager:** sent the new monitor's alerts to the project inbox.
2. **31 Mar 2026, Data engineer:** deprecated `customers_v1`, kept it refreshing for the hardship letters, and stopped maintaining `status`.
3. **1 Jul 2026, Billing systems analyst:** added postal addresses to `addresses`.
4. **Each month, Jul–Oct, Reporting analyst:** refreshed the board pack with the same query as last month.
5. **Ongoing, Finance reporting lead:** owned the slide, but never subscribed to the tables under it.

The five controls:

- **A.** Subscribe the owners of downstream reports to upstream change notices automatically, using lineage.
- **B.** Send alerts to a team's on-call roster, never a project inbox, and re-test every route when a project closes.
- **C.** Before changing what a row means, check every report downstream in lineage and tell its owner.
- **D.** Show the deprecated badge wherever a table is used, and warn when a report reads a deprecated object.
- **E.** When deprecating a table, set an end date and blank or rename columns that are no longer maintained.

Type the letter of the matching control in each decision's box, then press **Check**. Each control is used once. Press **Reset** to clear your answers.

## Hint

Read each control and ask: which decision would this have made visible?

## Check

Answers, five boxes, each one letter, any capitals, brackets or full stop ignored, with an optional `1-`, `1:` or `1)` in front and words after it. `Control B`, `B - alerts`, `B. Send alerts to a team's on-call roster` and `1-B` pass; `AB`, `A or B`, `B, A`, `B and A` and `decision A` fail. The key: 1-B, 2-E, 3-C, 4-D, 5-A.

It draws on: Reading lineage, all five clues, and The accusation (either chapter's versions).
