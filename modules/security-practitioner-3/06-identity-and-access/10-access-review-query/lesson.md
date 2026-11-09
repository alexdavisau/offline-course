+++
key = "access-review-query"
work_area = "editor"
editable = ["review.sql"]

[check]
type = "sql_rows"
seed = "../identity-seed.sql"
query = "review.sql"
ordered = true
columns = ["name", "owner"]
expected = [
  ["admmtang", "Michael Tang"],
  ["imarsh", "Ivy Marsh"],
  ["jdean", "Jo Dean"],
  ["lquill", "Luca Quill"],
  ["pmoreau", "NULL"],
  ["svc-chatbot", "NULL"],
  ["svc-scan-old", "Owen Price"],
  ["vendor-scan", "NULL"],
]

[run]
sql = "review.sql"
seed = "../identity-seed.sql"
+++
# Query for orphaned accounts

## Concept

An **access review** checks, on a schedule, that each account still has a reason to exist and a person who answers for it. Access management policies come in two kinds: **administrative** (business) ones are written rules, such as "managers confirm their team's access every quarter"; **logical** (technical) ones are enforced by systems, such as locking an account after failed sign-ins. A review is administrative. A query makes it complete and repeatable.

An account outlives its person in two ways:

- the owner **has left**: their last day is before today;
- the owner **isn't known**: none is recorded, or the id matches nobody in the staff list. These **orphaned** accounts are the easiest to miss, because a plain join drops them.

Compare dates with a fixed "today", never the computer's clock, so the answer is the same tomorrow.

## Example

A radio station finds studio keys held by nobody it knows:

```sql
SELECT k.tag, v.name
FROM keys AS k
LEFT JOIN volunteers AS v
  ON k.holder_id = v.id
WHERE v.id IS NULL
ORDER BY k.tag;
```

Output:

```
 tag   name
-----  ----
K-07
K-12
```

K-07 has no holder recorded; K-12's holder id isn't in the volunteer list. The station's tables aren't in this lesson, so the Example won't run here: press **Run** on Larkspur's in the Try it.

## Try it

Tom's quarterly access review starts with the accounts nobody should still have. Larkspur's tables:

- `today(day)`: one row, today's date;
- `staff(id, name, left_on)`: `left_on` is the person's last day, past or still to come, empty when none is set;
- `accounts(name, owner_id, privileged, active, jit)`: `owner_id` is the `staff.id` of the person who answers for the account, empty when nobody is recorded; `active` is 1 when it can sign in.

In `review.sql`, list every **active** account whose owner has left or isn't known, with two columns, in this order and with these names: `name` (the account) and `owner` (the owner's name from `staff`, left empty when there's no staff row). Sort by `name`.

Someone has left once their `left_on` is before the date in `today`: on their last day they still work here. Service accounts (`svc-…`) answer to their owner like any other account.

Press **Run** to see the starting query's table, then write yours and press **Check**. Press **Reset** to go back to the starting file.

## Hint

If an account with no owner, or an owner id nobody has, is missing, think about what your join does with an account that has no matching staff row, and which column you test for the gap.

## Check

The query's rows must be, in this order, with columns `name` and `owner`: admmtang (Michael Tang), imarsh (Ivy Marsh, who left yesterday), jdean (Jo Dean), lquill (Luca Quill), pmoreau (owner id 123, nobody in `staff`, so `owner` is NULL), svc-chatbot (no owner recorded), svc-scan-old (Owen Price, who left in 2025) and vendor-scan (no owner recorded). A `LEFT JOIN staff` on `owner_id`, `CROSS JOIN today`, `active = 1` and `(s.id IS NULL OR s.left_on < t.day)` passes, as does comparing with `(SELECT day FROM today)`.

Typical mistakes and what they give:

- an inner join drops pmoreau, svc-chatbot and vendor-scan;
- `owner_id NOT IN (SELECT id FROM staff WHERE …)` drops svc-chatbot and vendor-scan, because `NULL NOT IN (…)` is never true;
- testing `a.owner_id IS NULL` instead of `s.id IS NULL` drops pmoreau;
- `left_on <= t.day` adds tnakamura, whose last day is today;
- `left_on IS NOT NULL` adds tnakamura and rkaur, whose last day is 13 November;
- `date('now')` instead of `today` adds tnakamura on every day after 3 November 2026, and rkaur after the 13th;
- leaving out `active`, or no brackets round the `OR`, adds disabled accounts such as mtang and lfarrell;
- listing every service account adds svc-backup and svc-reports, whose owners still work here;
- no `ORDER BY`, or the columns in another order or unnamed, fails too.
