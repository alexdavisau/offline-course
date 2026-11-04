+++
key = "product-codes"
work_area = "editor"
editable = ["pattern.txt"]
project = true
builds_on = ["literals", "escaping", "character-classes", "ranges", "negated-classes"]

[check]
type = "criteria"

[[check.items]]
name = "every valid code matches"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["every valid code matches"]
timeout_secs = 15

[[check.items]]
name = "lower case rejected"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["lower case rejected"]
timeout_secs = 15

[[check.items]]
name = "wrong lengths rejected"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["wrong lengths rejected"]
timeout_secs = 15

[[check.items]]
name = "other separators rejected"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["other separators rejected"]
timeout_secs = 15

[[check.items]]
name = "letters and digits in their places"
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["letters and digits in their places"]
timeout_secs = 15

[[check.items]]
name = "no I or O in the letters"
optional = true
[check.items.check]
type = "python"
script = "../../_lib/regexcheck.py"
args = ["no I or O in the letters"]
timeout_secs = 15
+++
# Project: valid product codes

## Concept

This project brings no new idea. It puts together what this chapter taught: plain characters, escaping, classes and ranges, in one pattern that accepts every valid code and nothing else.

## Example

One step, on a sports club's data: its team codes are one capital and one digit.

```
[A-Z][0-9]
```

| Text | Matches? |
| --- | --- |
| `U9` | yes |
| `u9` | no |
| `U10` | no |

## Try it

Kenji Mori is cleaning up Larkspur's product list. A valid product code is two capital letters, a hyphen and four digits, such as `AB-1234`, and nothing else. Write one pattern in `pattern.txt` that matches every valid code and rejects everything else.

| Goal | Samples |
| --- | --- |
| every valid code matches | `AB-1234`, `ZQ-0007`, and two hidden |
| lower case rejected | `ab-1234`, `Ab-1234` |
| wrong lengths rejected | `AB-123`, `AB-12345`, `ABC-1234`, `A-1234` |
| other separators rejected | `AB1234`, `AB_1234`, `AB 1234`, `AB–1234` (an en dash, not a hyphen) |
| letters and digits in their places | `A1-1234`, `AB-12a4`, `12-ABCD` |

Stretch goal: new codes never use `I` or `O`, which look like `1` and `0`. Make your pattern reject `IO-1234` and `AO-0001` while `AH-1234` still matches.

Press **Check** to see which goals you've met. Press **Reset** to go back to the starting file.

## Hint

Write the code one position at a time: what may each of the seven characters be?

## Check

Mode `whole`, one goal per `goal` in `cases.toml`. Hidden valid codes `MX-9990`, `AA-0000`; hidden stretch rejects `AI-1234`, `OA-1234`, so I and O are each caught in both positions. The stretch goal needs a class with two runs and a gap, such as `[A-HJ-NP-Z]`. Draws on **Plain characters**, **Escaping: a backslash makes it plain**, **Writing a class**, **Ranges: [0-9] and [A-Z]** and **Negated classes: [^…]**.
