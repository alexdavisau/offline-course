+++
key = "asset-inventory"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../assets-seed.sql"
query = "query.sql"
ordered = true
expected = [
  ["LT-0104", "15-inch workstation"],
  ["LT-0105", "14-inch standard"],
  ["LT-0108", "13-inch light"],
]

[run]
sql = "query.sql"
seed = "../assets-seed.sql"
+++
# Query the inventory

## Concept

When someone leaves, their laptop should come back by their last day. One that doesn't is a device out of Larkspur's control, often still holding its data, so a leaver check is a standing question for the inventory.

It needs only what the SQL course taught, used with care:

- **Joining two tables** links each asset to the person who has it.
- **Finding NULLs with IS NULL**: an empty date means "not yet". A comparison with NULL is neither true nor false, so that row drops out of a `WHERE` unless you test `IS NULL` yourself.
- **Combining conditions with AND and OR**: put brackets round an `OR`, or the `AND`s bind first.
- **Dates between two days**: ISO dates compare as text. Decide whether the boundary day counts before you choose `<` or `<=`.

## Example

A library lends tablets to its staff:

```sql
SELECT d.tag, p.name
FROM devices AS d
JOIN people AS p
  ON d.lent_to = p.id
WHERE d.kind = 'tablet'
  AND (d.back_on IS NULL
    OR d.back_on > d.due_on)
ORDER BY d.tag;
```

Output:

```
 tag     name
-----  ---------
TB-03  Iris Wong
TB-07  Joe Park
```

TB-03 is still out; TB-07 came back late. A tablet back on its due day isn't listed. The library's tables aren't in this lesson, so the Example won't run here: press **Run** on Larkspur's in the Try it.

## Try it

Tom is checking leavers before the Hollin audit. Larkspur's tables:

- `staff(id, name, left_on)`: `left_on` is the person's last day, empty for people who still work here;
- `assets(tag, model, kind, assigned_to, returned_on, internet_facing, owner_id)`: `assigned_to` is the `staff.id` of the person who has it, and `returned_on` the day they handed it back, empty while they still have it.

In `query.sql`, list the `tag` and `model`, in that order, of every **laptop** whose holder has left and didn't hand it back by their last day: it's still out, or it came back after their `left_on` date. A laptop handed back on the last day itself was on time, so it isn't listed. Sort by `tag`.

Press **Run** to see the starting query's table, then write yours and press **Check**. Press **Reset** to go back to the starting file.

## Hint

If a laptop that's still out is missing, look at what your date comparison does with an empty `returned_on`. If a laptop that came back on time is listed, look at the boundary day.

## Check

The query's rows must be LT-0104 (15-inch workstation, back three days after Owen Price left), LT-0105 (14-inch standard, still with Priya Walsh, who left in January) and LT-0108 (13-inch light, back three days after Michael Tang left), in that order, with `tag` then `model`. A join on `assigned_to = id`, `left_on IS NOT NULL`, `kind = 'laptop'` and `(returned_on IS NULL OR returned_on > left_on)` passes, and so does `IFNULL(returned_on, '9999-12-31') > left_on`. Typical mistakes and what they give:

- `returned_on >= left_on` adds LT-0103, which Jo Dean handed back on their last day;
- leaving out the `IS NULL` test, or `NOT (returned_on <= left_on)`, drops LT-0105;
- no leaver test adds current staff's laptops (their `left_on` is empty);
- `left_on <> NULL` or `= NULL` returns no rows;
- no brackets round the `OR` adds Michael Tang's handheld scanner, back late too;
- no `kind` test adds Priya Walsh's phone and that scanner;
- no `ORDER BY`, or the wrong one, puts the rows in another order.
