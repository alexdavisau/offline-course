+++
key = "what-is-a-width"
work_area = "answer"

[check]
type = "answer"
expected = "4"
match = "number"
hint = "the width is the whole space the value gets. The number's own digits use some of it, and spaces fill the rest, in front."
+++
# What a width is

## Concept

A table lines up when every value in a column takes the same amount of room. That room is a **width**: a number of characters. A short value is **padded** with spaces until it fills the width.

Where the spaces go is the **alignment**:

- **right-aligned**: spaces in front, so the ends line up. Money is shown this way, so the units sit under each other.
- **left-aligned**: spaces after, so the starts line up. Names are shown this way.

A value that's already wider than the width isn't cut: it just takes more room, and the column goes out of line.

## Example

Three prices right-aligned in a width of 6, with `|` marking each edge:

```
|  4.50|
| 12.00|
|120.00|
```

`4.50` is 4 characters, so it gets 2 spaces in front; `120.00` is 6, so it gets none.

## Try it

Predict the result. The number 42 is shown right-aligned in a width of 6, between square brackets: `[` then the padded number then `]`.

How many spaces come between the `[` and the `4`? Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 4: the width is 6 and `42` uses 2 of it, so 4 spaces go in front. `6` is the slip of padding by the whole width; `0` puts the spaces after (left-aligned). Number words (`four`) pass.
