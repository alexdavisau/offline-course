+++
key = "what-is-a-function"
work_area = "answer"

[check]
type = "answer"
expected = "8"
match = "number"
hint = "work out each function first, then add the two answers. ABS takes the minus sign off."
+++
# What a function is

## Concept

A **function** is a ready-made tool with a name. You give it one or more values inside brackets, and it hands one value back.

For example, `LENGTH` counts the characters in a piece of text: `LENGTH('latte')` hands back 5. The values inside the brackets are what the function works on; when there are several, commas separate them.

A function can go anywhere a value can: in the `SELECT` list, in a calculation, or in a `WHERE`. In the `SELECT` list it's worked out once for every row, like any expression.

The next lessons each teach one useful function. This one is about the idea.

## Example

`ABS` takes the minus sign off a number:

| Expression | Value |
|---|---|
| `LENGTH('latte')` | 5 |
| `ABS(-4.5)` | 4.5 |
| `ABS(-4.5) + LENGTH('latte')` | 9.5 |

In the last one, each function is worked out first, then the two answers are added: 4.5 + 5 = 9.5.

## Try it

Predict the result. What does `ABS(-3) + LENGTH('mocha')` come to?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 8: `ABS(-3)` is 3 and `LENGTH('mocha')` is 5. 2 is the likely mistake, from reading `ABS(-3)` as -3.
