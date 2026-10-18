+++
key = "accusation-no-sql"
work_area = "answer"
project = true
builds_on = ["reading-lineage", "upstream-no-sql", "fresh-but-frozen-no-sql", "counted-twice-no-sql", "empty-inbox-no-sql", "who-was-told-no-sql"]

[check]
type = "answers"

[[check.items]]
label = "Deprecated table"
match = "regex"
expected = '(?i).*customers[\s_]*v1.*'
hint = "which table under the board pack is marked deprecated? (clue 1)"

[[check.items]]
label = "Column that stopped updating"
match = "regex"
expected = '(?i).*status.*'
hint = "which column of customers_v1 still says active for customers billing has closed? (clue 2)"

[[check.items]]
label = "Table that doubled customers"
match = "regex"
expected = '(?i).*address.*'
hint = "the feed is where the doubling shows. Which table brought the extra rows? (clue 3)"

[[check.items]]
label = "Inbox the alerts went to"
match = "regex"
expected = '(?i).*crm.*'
hint = "where does the failing monitor send its alerts? (clue 4)"

[[check.items]]
label = "Owner who was never told"
match = "regex"
expected = '''(?i).*(reporting|finance\s+lead|(pack|slide)('s|’s)?\s+owner|owner\s+of\s+the\s+(board\s+)?(pack|slide)).*'''
hint = "who owns the board pack slide, and are they on the notices list? (clue 5)"

[[check.items]]
label = "True number of active customers"
match = "number"
expected = "40"
hint = "the slide counts some customers twice and some closed accounts too. Which source is the truth?"

[[check.items]]
label = "Region on the slide Bellbird doesn't supply"
match = "regex"
expected = '(?i)\W*sydney\b.*'
optional = true
hint = "Bellbird supplies four regions. Look at the slide's bars again."
+++
# The accusation

## Concept

This is the chapter's project. There's no new idea in it. Name what went wrong, link by link, and give the Chief Data Officer the right number.

There's one box for each clue, in order, and one for the number. Each box ticks off on its own when you press **Check**.

## Example

A different case, at a café whose sales slide used an old menu table. One box filled in:

| Box | Answer |
|---|---|
| Old table still in use | menu_old |

## Try it

Fill in the boxes:

1. **Deprecated table:** the deprecated table still feeding the board pack.
2. **Column that stopped updating:** the column in that table nobody maintains any more.
3. **Table that doubled customers:** the table whose extra rows made some customers count twice.
4. **Inbox the alerts went to:** where the failing monitor's alerts went.
5. **Owner who was never told:** a board pack owner who received neither change notice.
6. **True number of active customers:** the number the board should have seen (a whole number).

**Stretch goal:** the slide shows a region Bellbird doesn't supply. Which one? It's optional, and the case passes without it.

Press **Check** as often as you like. Press **Reset** to clear your answers.

## Hint

Each box matches one clue, in order. Clues 2 and 3 explain why the slide says more than the truth.

## Check

Answers, six required boxes and one stretch, matched ignoring capitals: `customers_v1` (or `customers v1`); anything containing `status`; anything containing `address`; anything containing `crm` (as in `crm-migration`); anything containing `reporting` or `finance lead` (Finance reporting lead or Reporting analyst) or naming the owner by what they own (`slide owner`, `the slide's owner`, `board pack's owner`, `owner of the board pack`); the same pattern as `OWNER` in `_lib/clues.py`; the number 40; stretch, starting with `Sydney`.

It draws on: Reading lineage, Clue 1: Upstream, Clue 2: Fresh but frozen, Clue 3: Counted twice, Clue 4: The alarm in an empty room, and Clue 5: Who was told (this chapter's versions).
