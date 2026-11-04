+++
key = "capture-groups"
work_area = "editor"
editable = ["pattern.txt"]

[check]
type = "python"
script = "../../_lib/regexcheck.py"
timeout_secs = 15
+++
# Pulling out a field

## Concept

To take one field out of a line, write a pattern for the field **and enough of what's around it** to find the right place, then put one capturing group around the field alone. The text around the group must be there for a match, but only the group's text comes back.

A pattern for the field on its own often finds other text of the same shape: three digits can be part of a date, an address or a path. The text around it is what makes the match unique.

In this lesson the check runs `re.findall` on each line and compares the list it returns with the one it should be. It writes lists with double quotes, `["7"]`, where Python prints `['7']`.

## Example

A library's loan log, where the number wanted is the borrower's card, not the book:

```
book 4471 card 1022 due 2026-11-30
```

| Pattern | findall gives |
| --- | --- |
| `([0-9]{4})` | `["4471", "1022", "2026"]` |
| `card ([0-9]{4})` | `["1022"]` |

## Try it

Larkspur's web server writes one access-log line per request. The **status code**, the three digits straight after the quoted request, says how it went. For each line, findall must give only the status:

- `203.0.113.45 - - [2026-11-02T22:14:07+11:00] "GET /parcels/204 HTTP/1.1" 404 512` gives `["404"]`
- `198.51.100.20 - tellery [2026-11-02T22:15:30+11:00] "GET /status HTTP/1.1" 200 1043` gives `["200"]`
- `192.0.2.7 - - [2026-11-02T22:16:02+11:00] "POST /parcels HTTP/1.1" 201 87` gives `["201"]`

Write your pattern in `pattern.txt`, then press **Check**. Press **Reset** to go back to the starting file.

## Hint

Three digits alone also match the path's `204` and parts of the address and date. What always comes just before the status?

## Check

Mode `findall`: each line's list must be exactly the status. `" ([0-9]{3})` passes, and so does `HTTP/[0-9.]+" (\d{3})`. Hidden lines: one whose size is `-` and whose path holds `500`, one with two more quoted fields after the size, one whose path holds `301`, and an `HTTP/2.0` request from `203.0.113.250` (an address ending in three digits before a space).
