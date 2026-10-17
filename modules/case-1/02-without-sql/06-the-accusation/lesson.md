+++
key = "accusation-no-sql"
work_area = "answer"
project = true
builds_on = ["stale-travels", "as-of-no-sql", "gave-up-no-sql", "wrong-clock-no-sql", "the-threshold-no-sql", "the-mute-no-sql"]

[check]
type = "answers"

[[check.items]]
label = "Day the tile is really showing"
match = "regex"
expected = '(?i)\W*(?:(?:(?:[a-su-z][a-z]*|t(?:[a-gi-z][a-z]*|h(?:[a-tv-z][a-z]*)?)?)|19(?:st|th)?|10|2026)\W+)*(?:mon(?:day)?|19(?:st|th)?)(?:\W+(?:(?:[a-su-z][a-z]*|t(?:[a-gi-z][a-z]*|h(?:[a-tv-z][a-z]*)?)?)|19(?:st|th)?|10|2026))*\W*'
hint = "which day's row does the tile pick? (clue 1)"

[[check.items]]
label = "Job that gave up"
match = "regex"
expected = '(?i).*(deliver\w*[\s_-]*load|\bload(ing)?\s+job).*'
hint = "which job's runs gave up quietly this week? (clue 2)"

[[check.items]]
label = "What the freshness check measured"
match = "regex"
expected = '(?i).*(built|rebuil|build[\s_-]*time(stamp)?|load(ed)?[\s_-]*time|last[\s_-]*run|run[\s_-]*time|\bran\b).*'
hint = "which column did the freshness check look at? (clue 3)"

[[check.items]]
label = "Setting that delayed the alert"
match = "regex"
expected = '(?i).*(\b12\b|twelve|threshold).*'
hint = "what made the alert wait for two days of give-ups? (clue 4)"

[[check.items]]
label = "What silenced the alert"
match = "regex"
expected = '(?i).*(mut|suppress|snooz).*'
hint = "what happened to the alerts after the first one was sent? (clue 5)"

[[check.items]]
label = "Late deliveries, Tuesday to Thursday"
match = "number"
expected = "752"
hint = "a late delivery is one that wasn't on time. Start from Tuesday, and use the depot's own figures."

[[check.items]]
label = "On-time rate, Tuesday to Thursday"
match = "regex"
expected = '''(?i)\s*(75\.5\d*\s*(%|per\s*cent)?|0?\.755\d*)(\s+on\s+time)?\s*'''
optional = true
hint = "on-time deliveries as a percentage of all deliveries, Tuesday to Thursday, to one decimal place."
+++
# The accusation

## Concept

This is the chapter's project. There's no new idea in it. Name what went wrong, link by link, and give the Chief Operating Officer the real number.

There's one box for each clue, in order, and one for the number. Each box ticks off on its own when you press **Check**.

## Example

A different case, at a café whose specials board went stale. One box filled in:

| Box | Answer |
|---|---|
| Tile that went stale | specials board |

And one step of a count, on that café's figures: on Monday it served 120 coffees, and 114 were made within five minutes, so **6** were slow.

## Try it

The depot systems vendor's export, `depot_daily`, added up across the four depots for each day. This is the depot system's own count, not the warehouse copy (which has nothing after Monday):

| day | deliveries | on_time |
|---|---|---|
| Thu 2026-10-15 | 1163 | 1153 |
| Fri 2026-10-16 | 1221 | 1207 |
| Mon 2026-10-19 | 1190 | 1179 |
| Tue 2026-10-20 | 1165 | 979 |
| Wed 2026-10-21 | 1175 | 838 |
| Thu 2026-10-22 (to 14:00) | 735 | 506 |

Fill in the boxes:

1. **Day the tile is really showing:** the day behind the 99% on the big screen.
2. **Job that gave up:** the job that stopped bringing in new data, quietly.
3. **What the freshness check measured:** the clock the check looked at.
4. **Setting that delayed the alert:** what made the alert wait two days.
5. **What silenced the alert:** what happened once it was sent.
6. **Late deliveries, Tuesday to Thursday:** how many deliveries were late from Tuesday 20 to Thursday 22 October (a whole number).

**Stretch goal:** the on-time rate for the same three days, as a percentage to one decimal place: the number the COO should give the executive. It's optional, and the case passes without it.

Press **Check** as often as you like. Press **Reset** to clear your answers.

## Hint

Each box matches one clue, in order. For the count, the scanners went down early on Tuesday.

## Check

Answers, six required boxes and one stretch, matched ignoring capitals and a trailing full stop. The five naming boxes use the same patterns as `LABELS` in `_lib/clues.py`: Monday 19 October (words and the numbers 19, 10 and 2026, including `19` or `Monday`/`Mon`; naming the 15th, the 22nd or Thursday too, or a time like `19:00`, fails); `deliveries_load`, `deliveries load` or `the load job`; anything containing `built`, `rebuil`, `build time`, `load time` or `last run`; anything containing `12`, `twelve` or `threshold`; anything containing `mut` (mute, muted), `suppress` or `snooze`. The count is the number 752 (`752 late deliveries`, `seven hundred and fifty-two` pass; 763 from Monday, 787 for the whole export, 2323 on time and 3075 every delivery fail). Stretch: `75.5`, `75.54`, `75.5%`, `75.5 per cent` or `0.755`.

It draws on: Stale travels downstream, Clue 1: What day is "today"?, Clue 2: The job that gave up politely, Clue 3: The wrong clock, Clue 4: The alarm that waited, and Clue 5: Hushed (this chapter's versions).
