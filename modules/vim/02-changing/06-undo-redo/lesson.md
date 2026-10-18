+++
key = "undo-redo"
work_area = "answer"

[check]
type = "answer"
expected = '''["'`]?[Gg]reen\s+[Bb]lue["'`]?'''
match = "regex"
hint = "each u takes back one change, newest first, and Ctrl-r puts back the last one you took back."
+++
# Undo and redo

## Concept

`u` **undoes** your last change. Press it again to undo the change before that, and so on, newest first.

`Ctrl-r` (hold `Ctrl` and press `r`) **redoes**: it puts back the change you last undid.

One change is one command: a `dw`, a `dd`, a `ciw` with the text you typed, or everything typed between pressing `i` and pressing `Esc`. Both keys work in Normal mode, so press `Esc` first if you're typing.

Undo is your safety net. You don't need `:q!` to recover from a mistake: press `u` until the file is right again.

## Example

The line `one two three`, with the cursor on the `o` of `one`:

| You press | The line afterwards |
|---|---|
| `dw` | `two three` |
| `u` | `one two three` |
| `Ctrl-r` | `two three` |

## Try it

Predict the result. The line reads `red green blue`, and the cursor is on the `r` of `red`. You press `dw`, `dw`, `u`, `u`, then `Ctrl-r`. What does the line read now?

Type the words in the answer box, then press **Check**. Press **Reset** to clear your answer.

From now on, when a Neovim task goes wrong, try `u` before you quit.

## Check

The answer must be `green blue`: the two `dw` presses leave `blue`, the two `u` presses take both back, and `Ctrl-r` puts back the first `dw`.

An answer box can't watch keys being pressed, and a saved file can't show how it got there, so this lesson checks that you can predict what undo and redo do.
