+++
key = "what-is-a-pattern"
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = "^ and $ pin the match to the whole line: exactly three digits, nothing before them and nothing after them. A space counts as something."
+++
# Patterns in Vim

## Concept

What you type after `/` is a **pattern**, not just text. Some characters stand for something else:

| Character | Means |
|---|---|
| `.` | any one character |
| `*` | the thing before it, any number of times (even none) |
| `^` and `$` | the start and the end of the line |
| `\d` | any digit, 0 to 9 |
| `\<` and `\>` | the start and the end of a word |

So `/^#` finds lines that start with `#`, and `/\<cat\>` finds `cat` as a whole word, as `*` does.

Vim's default is that many other special characters need a backslash to be special: `\+` for "one or more", `\{3}` for "exactly 3". Start the pattern with `\v` (**very magic**) and they don't: `\v\d+` and `\v\d{3}` work as they do in most other tools. Then a real `+` or `{` needs the backslash instead.

To search for a special character itself, put a backslash before it: `/3\.5` finds `3.5`, not `305`.

## Example

The pattern `\v^\d+ ` (very magic: digits at the start of the line, then a space):

| Line | Matches? |
|---|---|
| `12 eggs` | yes |
| `eggs 12` | no: the digits aren't at the start |
| `7 apples` | yes: one digit is "one or more" |
| `12eggs` | no: no space after the digits |

## Try it

Predict the result. A file has these five lines (the last one starts with a space):

```
123
1234
12a
999
 456
```

How many of the lines does `/\v^\d{3}$` match?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 2 (number words such as "two" pass): `123` and `999`. 3 (counting `1234`, or ` 456`), 4 and 5 fail, with the hint line.
