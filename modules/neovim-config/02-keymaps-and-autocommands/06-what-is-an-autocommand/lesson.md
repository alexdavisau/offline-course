+++
key = "what-is-an-autocommand"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "count the writes: the event happens once for each one."
+++
# What an autocommand is

## Concept

A mapping runs when you press keys. An **autocommand** runs by itself, when something happens in Neovim. Each kind of happening is an **event**, with a name:

- `BufReadPost`: just after a file is opened and read in;
- `InsertLeave`: just after you leave Insert mode;
- `BufWritePre`: just **before** a file is written (saved). `Pre` means before;
- `BufWritePost`: just **after** a file is written. `Post` means after.

Every time the event happens, the autocommand runs again: there's no limit to how often. If you never cause the event, it never runs.

## Example

An autocommand on `BufWritePre` prints `saving`. You type `:w` twice, then quit with `:q`.

Each `:w` writes the file once, and `:q` writes nothing. So `saving` is printed **2** times.

## Try it

An autocommand on `BufWritePre` prints `saving`. You type `:w` three times.

How many times is `saving` printed? Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3.
