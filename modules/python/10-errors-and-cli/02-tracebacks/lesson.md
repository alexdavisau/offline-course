+++
key = "tracebacks"
work_area = "answer"

[check]
type = "answers"

[[check.items]]
label = "Line number where it failed"
match = "number"
expected = "4"
hint = "the File line nearest the bottom is where the error happened. The ones above it are the calls that led there."

[[check.items]]
label = "Kind of error"
match = "regex"
expected = '''(?i)zero ?division ?error'''
hint = "the kind is the first word of the very last line."
+++
# Reading a traceback

## Concept

A traceback is read **from the bottom up**.

- The **last line** is the kind of exception, then a colon and a message: what went wrong.
- Just above it is the **line of code** that failed, and above that, `File "main.py", line 12, in total`: where that code is. The `^^^` marks point at the part of the line that failed.
- Higher up are the calls that led there, oldest at the top: the main code called a function, which called another, and so on.

So the bottom `File` line is where it failed. But the cause is often higher up: a function that failed on bad input was usually handed it by its caller.

## Example

```
Traceback (most recent call last):
  File "main.py", line 7, in <module>
    print(per_box(12, boxes))
          ~~~~~~~^^^^^^^^^^^
  File "main.py", line 2, in per_box
    return items // count
           ~~~~~~^^~~~~~~
ZeroDivisionError: division by zero
```

It failed on line 2, inside `per_box`, dividing by zero. Line 7, which called it, passed `boxes`, and `boxes` must have been 0.

## Try it

A program stopped with this traceback:

```
Traceback (most recent call last):
  File "main.py", line 9, in <module>
    print(average(scores))
          ~~~~~~~^^^^^^^^
  File "main.py", line 4, in average
    return total / len(numbers)
           ~~~~~~^~~~~~~~~~~~~~
ZeroDivisionError: division by zero
```

Type the line number where it failed (a whole number) in the first box, and the kind of error in the second, then press **Check**. Press **Reset** to clear your answers.

## Check

Two boxes. The line number must be 4, the `File` line nearest the bottom; 9 is the line that called `average`. The kind must be `ZeroDivisionError` (capitals and spaces between the words don't matter). The cause: `scores` was an empty list, so `len(numbers)` was 0.
