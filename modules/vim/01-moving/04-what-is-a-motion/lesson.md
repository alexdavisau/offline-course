+++
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "dj removes the line you're on as well as the one below."
+++
# Motions and operators

## Concept

A **motion** is a Normal-mode command that moves the cursor. `h j k l` are motions, and you'll meet more soon.

An **operator** is a command that changes text. `d` (for *delete*) is the first one. On its own `d` does nothing visible: it waits for a motion. Then it deletes everything the motion moves over.

- `dj`: the motion `j` goes from this line to the line below, so `dj` deletes **both** lines.
- `dl`: the motion `l` goes one letter right, so `dl` deletes the letter under the cursor.

Pressing the operator twice acts on the whole current line. So `dd` deletes the line the cursor is on.

This pairing is what makes Vim fast to use: every new motion you learn works with every operator.

## Example

A file holds four lines, and the cursor is on line 1:

```
apples
pears
plums
figs
```

| You press | The file afterwards |
|---|---|
| `dd` | `pears`, `plums`, `figs` (line 1 gone) |
| then `dj` | `figs` (`pears` and `plums` gone) |

## Try it

Predict the result. A file has 5 lines, and the cursor is on line 2. You press `dj`. How many lines are left in the file?

Type the number in the answer box, then press Check. Press Reset to clear your answer.

## Check

The answer must be the number 3.
