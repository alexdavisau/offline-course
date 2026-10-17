+++
key = "modes"
work_area = "answer"

[check]
type = "answer"
expected = "2"
match = "number"
hint = "after i, keys type letters instead of running commands."
+++
# What a mode is

## Concept

**Vim** is a text editor: a program for changing text files. **Neovim** is a modern version of Vim, and it's the one you'll use here. In this module, "Vim" means either.

Most editors type a letter whenever you press its key. Vim doesn't, because it has **modes**. A mode decides what your keys do.

- **Normal mode** is where Vim starts. Keys are commands: they move around the file, delete text, and so on. Pressing `x` doesn't type an *x*; it deletes a letter.
- **Insert mode** is for typing. Keys put letters into the file, as in any other editor.

Press `i` in Normal mode to switch to Insert mode. Press `Esc` to go back to Normal mode. If you're ever unsure which mode you're in, press `Esc`: afterwards you're always in Normal mode.

![Vim starts in Normal mode, where keys are commands. Press i to go to Insert mode, where keys type text. Press Esc to go back to Normal mode.](assets/vim-modes.png)

## Example

You open a file and you're in Normal mode. Then:

| You press | Mode afterwards | What happens |
|---|---|---|
| `i` | Insert | Nothing changes yet. Vim waits for typing |
| `h` `i` | Insert | The letters *hi* are typed into the file |
| `Esc` | Normal | Typing stops. Keys are commands again |

While you're in Insert mode, Neovim shows `-- INSERT --` at the bottom of the screen.

## Try it

Predict the result. You open an empty file, so you're in Normal mode. You press `i`, then press `x` twice. How many *x*'s are now in the file?

Type the number in the answer box, then press Check. Press Reset to clear your answer.

## Check

The answer must be the number 2: after `i` you're in Insert mode, so both presses of `x` type a letter.
