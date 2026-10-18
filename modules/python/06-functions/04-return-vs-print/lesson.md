+++
key = "return-vs-print"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)["'`]?none["'`]?'''
match = "regex"
hint = "x holds what the function gave back, not what it printed."
+++
# Showing a value or giving it back

## Concept

A function can do two different things with a result:

- **print** it: the value appears on the screen, and that's all. The program can't use it afterwards.
- **return** it: the value is handed back to the line that called the function, which can store it, add to it or print it.

```python
def show_tip(bill):
    print(bill // 10)

def tip(bill):
    return bill // 10
```

`show_tip(80)` shows 8 on the screen and gives back nothing. `tip(80)` shows nothing, but gives back 8, which the caller can store or print.

A function that never reaches a `return` still gives something back: `None`, the "nothing" value from **Building a list**. Printing it shows the word `None`.

## Example

```python
def tip(bill):
    return bill // 10

t = tip(80)
print(t + 1)
```

`tip(80)` hands back 8, which is stored in `t`, so the program prints **9**.

## Try it

Predict the result. This program has a function that prints but doesn't return:

```python
def shout(word):
    print(word.upper())

x = shout("hi")
print(x)
```

Running it prints two lines. What does the second line, from `print(x)`, show? Type exactly what appears in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `None`, in any capitals, with or without quotes. `shout("hi")` prints `HI` as it runs, but it has no `return`, so it gives back `None`, and that's what `x` holds. `HI` and `hi` are the slip of thinking `x` holds what was printed.
