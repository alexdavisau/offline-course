+++
key = "python-prompt"
work_area = "answer"

[check]
type = "answer"
expected = '2\.5'
match = "regex"
hint = "Python writes the number back in its own shortest form: start Python and try it."
+++
# Python's prompt

## Concept

Started on its own in a terminal, Python opens its **prompt**. It prints its version, then `>>>`, and waits. Type a line of Python after the `>>>` and press Enter: Python runs it at once and shows the result on the next line.

Type just a value, and Python shows it back, written its own way. Text you type in double quotes comes back in single quotes, for instance.

To leave the prompt, type `exit()` and press Enter.

<!-- os: windows -->
To start it, type `py` in PowerShell and press Enter.
<!-- /os -->

<!-- os: macos -->
To start it, type `python3` in Terminal and press Enter.
<!-- /os -->

<!-- os: linux-other -->
To start it, type `python3` in a terminal and press Enter.
<!-- /os -->

## Example

Sam starts Python, types `42`, then `"Good night"`, then leaves:

```
Python 3.12.4 (main, Jun  6 2024, 18:26:44) [GCC 11.4.0] on linux
Type "help", "copyright", "credits" or "license" for more information.
>>> 42
42
>>> "Good night"
'Good night'
>>> exit()
```

The lines after `>>>` are what Sam typed; each line under one is Python's reply.

## Try it

Start Python's prompt on your computer. Type `2.50` and press Enter.

What does Python show? Type it in the answer box, then press **Check**. Leave the prompt with `exit()` when you're done. Press **Reset** to clear your answer.

## Hint

Type exactly what Python printed on the line under your `2.50`, not what you typed.

## Check

The answer must be `2.5`: Python shows a number in its shortest form, dropping the zero at the end. `2.50` is what was typed, not what Python shows.
