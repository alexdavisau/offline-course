+++
key = "what-is-null"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "a NULL colour isn't \"not ginger\". It's unknown, so the test leaves that row out."
+++
# What NULL is

## Concept

Sometimes a table has no value to store: a customer who never gave an email, say. The box isn't left blank, and it isn't 0. It holds **NULL**, which means "no value here: unknown".

An unknown can't pass a test. Is an unknown colour `'ginger'`? Nobody knows. Is it **not** `'ginger'`? Nobody knows that either. A comparison with NULL is never true, so a filter drops the row, whichever comparison you write:

- `WHERE colour = 'ginger'` leaves out a NULL colour;
- `WHERE colour <> 'ginger'` leaves it out too.

This surprises nearly everyone at first. The next lesson shows how to ask for the NULLs on purpose.

## Example

A made-up table called `friends`:

| name | city |
|---|---|
| Asha | Perth |
| Ben | NULL |
| Cara | Sydney |
| Dev | Perth |
| Eli | NULL |
| Fay | Hobart |

`WHERE city <> 'Perth'` keeps **two** rows: Cara and Fay. Ben and Eli aren't "not Perth": their city is unknown, so the test isn't true for them, and they're left out.

## Try it

Predict the result. Here's a table called `cats`:

| name | colour |
|---|---|
| Mochi | black |
| Pip | NULL |
| Toast | ginger |
| Ink | black |
| Dot | NULL |
| Fig | grey |
| Moss | ginger |

How many rows does `WHERE colour <> 'ginger'` keep?

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3: Mochi, Ink and Fig. 5 is the likely mistake, from counting Pip and Dot, whose colour is NULL.
