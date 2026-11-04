+++
key = "what-is-awk"
revision = 1
work_area = "answer"

[check]
type = "answer"
expected = "14"
match = "number"
hint = "count the words from the left, starting at 1."
+++
# awk: lines into fields

## Concept

`awk` reads a file line by line and splits each line into **fields**:

- by default, at runs of spaces, so two spaces in a row don't make an empty field (unlike `cut`);
- `$1` is the first field, `$2` the second, and so on;
- `NF` is the number of fields, so `$NF` is the **last** one;
- `-F,` splits at commas instead, for a CSV file.

An awk program goes in single quotes, and `{ print … }` prints for every line:

```
awk '{ print $2 }' scores.txt
awk -F, '{ print $1 }' members.csv
```

`print $1, $2` prints two fields with a space between them.

## Example

```
$ echo 'Mon swim 25 laps' | awk '{ print $NF }'
laps
```

`$NF` is the last field, the fourth here. Your prompt will look different.

## Try it

What does this print?

```
$ echo '2026-11-03 SYD 14 ok' | awk '{ print $3 }'
```

Type what it prints (a whole number), then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 14, the third field. `SYD` is the second field, and `ok` would be `$NF`.
