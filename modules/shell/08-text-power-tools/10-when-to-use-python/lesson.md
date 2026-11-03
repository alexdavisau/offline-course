+++
key = "when-to-use-python"
revision = 1
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Which two jobs are better done in Python than with awk and the other text tools?"
hint = "awk splits at every comma and knows nothing about dates."

[[check.items.options]]
text = "Reading a CSV whose addresses contain commas inside quotes, such as `\"12 Dock Rd, Botany\"`"
correct = true
why = "`-F,` splits at every comma, quoted or not, so the fields shift. Python's `csv` module reads the quotes properly."

[[check.items.options]]
text = "Counting how many lines of a log have each status code"
why = "One field, counted per value: a short awk line, or `cut`, `sort` and `uniq -c`."

[[check.items.options]]
text = "Working out how many days late each delivery was, from its due and delivered dates"
correct = true
why = "Date arithmetic (months of different lengths, leap years) needs a real date library, such as Python's `datetime`."

[[check.items.options]]
text = "Printing the third column of a file split by spaces"
why = "That's `awk '{ print $3 }'`, exactly what awk is for."
+++
# When to stop and use Python

## Concept

awk, sed, grep and tr are quick for text that comes in lines and fields. Some jobs outgrow them, and then a short Python program is clearer and safer. The signs:

- **Quoted fields with commas inside**, such as `"Smith, Jo",42`. `-F,` splits at every comma, so the fields shift. Python's `csv` module understands the quotes.
- **Records over several lines**, such as a value that wraps onto a second line.
- **Date arithmetic**: days between two dates, or a date plus 30 days. The text tools see dates as plain text.
- **More than a screen of awk**: a program that long is easier to read, test and change in Python.

The Python course covers files, the `csv` module and dates.

## Example

Totalling a column of a plain CSV, with no quotes and no dates, stays an awk job:

```
$ awk -F, 'NR > 1 { t += $2 } END { print t }' fees.csv
315
```

Your prompt and paths will look different.

## Try it

Choose 2 answers, then press **Check**. Press **Reset** to clear your picks.

## Check

Choices (a) and (c): commas inside quoted fields break `-F,`, and dates need real date arithmetic. Counting per status code and printing a column are what awk does best.
