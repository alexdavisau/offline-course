+++
key = "what-is-a-dict"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "a label that's already on the board just gets a new value. Only a new label adds an entry."
+++
# What a dictionary is

## Concept

A list finds things by **position**. Often you'd rather find them by **name**: the price of a Mocha, the score of the Owls. A **dictionary** (a **dict** for short) does that. It holds pairs: a **key**, the label you look up, and its **value**, what the label stands for.

Each key appears once. Give a key that's already there a new value, and its old value is replaced: there's still one entry for it. Give a new key a value, and a new entry is added.

Think of a coat check. Each ticket number is a key, and the coat on its hook is the value. Hang a different coat on hook 12 and there are still the same number of hooks in use.

## Example

A pantry list starts with `rice: 2` and `oats: 1`.

1. Rice goes up to 3: `rice` now holds 3. Still 2 entries.
2. Flour arrives: a new key, `flour: 1`. Now 3 entries.
3. Oats go down to 0: `oats` holds 0. Still 3 entries, because a value of 0 is still a value.

## Try it

Predict the result. A scoreboard starts with two entries: `Owls: 3` and `Bats: 5`. Then, in order:

1. The Owls score again, so `Owls` becomes 4.
2. The Foxes join, with `Foxes: 0`.
3. The Bats score, so `Bats` becomes 6.

How many entries are on the board at the end? Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3: Owls, Bats and Foxes. Changing the Owls' and the Bats' values replaces them, and only the Foxes add an entry. `5` is the slip of counting each change as a new entry; `2` forgets the Foxes. Number words (`three`) pass.
