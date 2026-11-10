+++
key = "triage-findings"
work_area = "editor"
editable = ["query.sql"]

[check]
type = "sql_rows"
seed = "../assets-seed.sql"
query = "query.sql"
ordered = true
expected = [
  [101, "WEB-TRK-01", 9.8],
  [114, "BKG-03", 9.0],
  [103, "BKG-02", 8.1],
  [102, "BKG-01", 8.1],
  [104, "WEB-TRK-01", 7.0],
]

[run]
sql = "query.sql"
seed = "../assets-seed.sql"
+++
# Triage findings in SQL

## Concept

**Prioritisation** turns a pile of findings into an order of work. The exam names two inputs:

- **severity assessment**: the CVSS score and its band (**CVSS scores**), weighed with what **Prioritising vulnerabilities** added, such as exposure: a flaw the internet can reach comes first;
- **penetration test report review**: a pen test shows which findings an attacker could really use, and in what chain, so its report moves findings up or down the list.

A first cut is a query: open findings, high or critical, on internet-facing assets, worst first. Two cautions:

- each band includes its lower edge: 7.0 is high, not medium;
- when two rows can tie, `ORDER BY` needs a second column, or their order is left to chance.

## Example

A school's scanner keeps its findings in `issues`:

```sql
SELECT id, host, score
FROM issues
WHERE fixed = 0
  AND score >= 9
ORDER BY score DESC, id;
```

Output:

```
id    host    score
---  -------  -----
S-4  web-01     9.8
S-2  mail-01    9.1
S-7  web-01     9.1
```

S-2 and S-7 tie on 9.1, so the second column, `id`, decides: S-2 comes first every time. The school's table isn't in this lesson, so press **Run** on Larkspur's in the Try it.

## Try it

Tom wants this week's first cut. Larkspur's `findings(id, asset_tag, cvss, severity, found_on, status)` holds every scanner finding, with `status` `open` or `closed`; `asset_tag` is a tag in `assets`, whose `internet_facing` is 1 for an asset the internet can reach, 0 for one it can't, and empty while nobody has checked.

In `query.sql`, list the `id`, `asset_tag` and `cvss`, in that order, of every **open** finding that is **high or critical**, on an asset whose `internet_facing` is 1. Put the highest CVSS first; when two scores are equal, the finding found earlier comes first.

Press **Run** to see the starting query's table, then write yours and press **Check**. Press **Reset** to go back to the starting file.

## Hint

If 104 is missing, look at where the high band starts. If 102 and 103 are the wrong way round, look at the second thing to sort by.

## Check

The query's rows must be 101 (WEB-TRK-01, 9.8), 114 (BKG-03, 9.0), 103 (BKG-02, 8.1, found 22 September), 102 (BKG-01, 8.1, found 8 October) and 104 (WEB-TRK-01, 7.0), in that order, with `id`, `asset_tag` and `cvss`. A join on `asset_tag = tag` with `status = 'open'`, `internet_facing = 1`, and `cvss >= 7` or `severity IN ('high', 'critical')`, ordered by `cvss DESC, found_on`, passes; so does `asset_tag IN (SELECT tag FROM assets WHERE internet_facing = 1)`. Typical mistakes and what they give:

- `cvss > 7` drops 104, exactly 7.0;
- no `status` test adds the closed criticals 105, 120 and 121;
- no `internet_facing` test adds 106, 110, 111, 116 and 119;
- `asset_tag NOT IN (SELECT tag FROM assets WHERE internet_facing = 0)` adds 119 on TEST-08, whose `internet_facing` is empty: NULL is in neither list;
- `severity = 'critical' OR severity = 'high'` without brackets adds open highs inside and closed ones;
- no `ORDER BY`, `ASC`, no second column, `found_on DESC` or `id` as the second column puts the rows in another order.
