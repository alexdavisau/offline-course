+++
key = "ask-the-version"
work_area = "answer"

[check]
type = "answer"
expected = "0"
match = "number"
hint = "has gives 1 only when this Neovim is that version or later. Is yours version 99?"
+++
# Asking Neovim its version

## Concept

A config can ask the Neovim running it how new it is, before it uses something only newer versions have.

`has('nvim-0.10')` gives `1` when this Neovim is version 0.10 or later, and `0` when it's older. Change the number in the quotes to ask about another version.

`:echo` shows a value at the bottom of the screen: type `:echo has('nvim-0.10')` in Normal mode and press Enter to see the answer.

Start Neovim with `nvim --clean` for this. `--clean` leaves out your own config, as every lesson in this course does, so nothing you've set up gets in the way.

## Example

On Neovim 0.10.4, Jo types:

```
:echo has('nvim-0.8')
```

and Neovim shows **1** at the bottom: 0.10.4 is later than 0.8.

## Try it

Open a terminal on your computer and start Neovim with `nvim --clean`. Type `:echo has('nvim-99.0')` and press Enter.

What does Neovim show? Type the number (a whole number) in the answer box, then press **Check**. Close Neovim with `:q` when you're done. Press **Reset** to clear your answer.

## Hint

Neovim versions are well short of 99 so far.

## Check

The answer must be the number 0: no Neovim is version 99.0 yet, so `has('nvim-99.0')` is false. `1` is the Example's answer, for a version the Neovim already is.
