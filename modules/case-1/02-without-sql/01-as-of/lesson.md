+++
key = "as-of-no-sql"
work_area = "answer"

[check]
type = "answer"
expected = '(?i)\W*(?:(?:(?:[a-su-z][a-z]*|t(?:[a-gi-z][a-z]*|h(?:[a-tv-z][a-z]*)?)?)|19(?:st|th)?|10|2026)\W+)*(?:mon(?:day)?|19(?:st|th)?)(?:\W+(?:(?:[a-su-z][a-z]*|t(?:[a-gi-z][a-z]*|h(?:[a-tv-z][a-z]*)?)?)|19(?:st|th)?|10|2026))*\W*'
match = "regex"
hint = "two days show 99.1. Which one does the tile's sorting put first?"
+++
# Clue 1: What day is "today"?

## Concept

**Question:** which day's figure is the tile really showing?

Every number describes a moment: its **as-of** date (or "as at" time). "99% on time" means nothing until you know *when* it was 99%. A tile that shows its as-of date can tell you it's old. A tile without one can't.

Some dashboards are set to **show the last good value** when today's figure isn't ready, so the tile is never blank. Without an as-of date, that last good value looks exactly like a live one.

In this chapter the queries have already been run for you. Each clue shows a query's output as a table, and you read it like a detective reads a statement.

## Example

A gym's lobby screen has a tile, "Classes booked today", with no date on it. It reads the table `bookings_daily`, sorts the rows by day with the newest first, and shows the top row's number:

| day | booked |
|---|---|
| 2026-10-12 | 40 |
| 2026-10-13 | 42 |

Newest first, the top row is 2026-10-13. So the tile says **42**, from Tuesday 13 October, whatever day it is now.

## Try it

The tile "On-time deliveries today" reads the table `ontime_daily`. It sorts the rows by `day`, newest first, and shows the top row's `pct` (the on-time percentage). The tile shows no date.

Here is everything in `ontime_daily` right now, on Thursday 22 October at 14:45:

| day | deliveries | on_time | pct | built_at |
|---|---|---|---|---|
| 2026-10-15 | 1163 | 1153 | 99.1 | 2026-10-22 14:00 |
| 2026-10-16 | 1221 | 1207 | 98.9 | 2026-10-22 14:00 |
| 2026-10-19 | 1190 | 1179 | 99.1 | 2026-10-22 14:00 |

Which day's figure is the tile showing?

Type the day in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Evidence

Comments on the tile's catalogue page:

> **2026-09-02 09:15** · Operations manager
>
> Can we drop the "as at" timestamp? It clutters the tile on the big screen.

> **2026-10-21 11:20** · Graduate analyst, Customer service
>
> Customer service took about 140 late-parcel calls yesterday, but this tile still says 99%. Is it live?

The first comment got one reply, and the timestamp came off the tile in September. The second has no replies.

## Hint

Sort the three rows the way the tile does, then look at the top one.

## Check

The answer must name Monday 19 October: words and the numbers 19, 10 and 2026, including `19` (`2026-10-19`, `19/10`, `19 Oct`, `October 19th`) or the word `Monday` or `Mon`, any capitals, a trailing full stop allowed. The same pattern as `DAY` in `_lib/clues.py`. An answer that also names the 15th, the 22nd or Thursday (`Monday, not Thursday`), or a time such as `19:00`, fails. `2026-10-22` and `Thursday` (today), `2026-10-15` (the other 99.1) and `2026-10-20` (when the outage began) fail.
