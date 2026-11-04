+++
key = "what-is-a-class"
work_area = "answer"

[check]
type = "choice"

[[check.items]]
label = "Your answer"
question = "Choose 3: which texts does the pattern `b[aeiou]g` match as a whole?"
hint = "the class takes the place of exactly one character."

[[check.items.options]]
text = "`bag`"
correct = true
why = "`a` is in the class."

[[check.items.options]]
text = "`big`"
correct = true
why = "`i` is in the class."

[[check.items.options]]
text = "`bug`"
correct = true
why = "`u` is in the class."

[[check.items.options]]
text = "`bg`"
why = "The class must match one character, and there's none between `b` and `g`."

[[check.items.options]]
text = "`bang`"
why = "The class matches one character, `a`, and then `n` isn't `g`."
+++
# Character classes

## Concept

Square brackets make a **character class**: a set of characters, any one of which can fill one position. `[xyz]` matches `x`, `y` or `z`.

However many characters the class lists, it matches **exactly one** character in the text. So `s[ai]t` matches `sat` and `sit`, but not `set` (`e` isn't in the class), `st` (nothing there) or `sait` (two characters where the class allows one).

A dot allows any character in its place; a class allows only the ones you list.

## Example

The pattern `gr[ae]y`:

| Text | Matches? |
| --- | --- |
| `grey` | yes |
| `gray` | yes |
| `groy` | no: `o` isn't in the class |
| `greay` | no: two characters where the class allows one |

## Try it

Tick three answers, then press **Check**. Press **Reset** to clear your picks.

## Check

Choice (a, b, c): `bag`, `big`, `bug`. `bg` has nothing for the class to match; `bang` has two characters between `b` and `g`.
