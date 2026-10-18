+++
key = "what-is-an-autocommand"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "the code runs every time the event happens."
+++
# What an autocommand is

## Concept

A mapping runs when you press keys. An **autocommand** runs code by itself when an **event** happens: Neovim names many moments as events, and you can attach code to any of them.

Some events:

- `BufReadPost`: just after a file is read into Neovim;
- `BufWritePre`: just **before** a file is written to disk (`Pre` means before);
- `BufWritePost`: just **after** it's written (`Post` means after).

The code runs every time its event happens, not once.

## Example

An autocommand on `BufReadPost` prints `opened`. You open one file, then another, then a third. Each file read is one `BufReadPost`, so `opened` is printed **3** times.

## Try it

An autocommand on `BufWritePre` prints `saving`. You type `:w` three times. How many times is `saving` printed? Type a whole number in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

Each `:w` writes the file once. How many writes is that?

## Check

The answer must be the number 3. 1 (only the first time) and 0 fail.
