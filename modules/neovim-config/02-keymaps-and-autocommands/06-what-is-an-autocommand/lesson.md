+++
key = "what-is-an-autocommand"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "the event happens every time a file is about to be written."
+++
# What an autocommand is

## Concept

A mapping runs when you press keys. An **autocommand** runs code when an **event** happens, without you pressing anything for it.

Neovim names its events. Three of them:

- `VimEnter`: Neovim has finished starting. It happens once.
- `BufWritePre`: a file is about to be written. "Pre" means before: the code runs just before the file is saved to disk.
- `BufWritePost`: a file has just been written. "Post" means after.

An autocommand runs **every time** its event happens: an event that happens five times runs the code five times.

## Example

An autocommand on `VimEnter` prints `hello`. You start Neovim, then type `:w` three times.

`hello` is printed **once**: `VimEnter` happened once, at start, and saving a file isn't that event.

## Try it

Predict the result. An autocommand on `BufWritePre` prints `saving`. You type `:w` three times.

How many times is `saving` printed? Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3. 1 and 0 fail.
