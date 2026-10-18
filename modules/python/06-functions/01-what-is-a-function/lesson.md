+++
key = "what-is-a-function"
work_area = "answer"

[check]
type = "answer"
expected = "14"
match = "number"
hint = "each use of double is replaced by the number it gives back. Work out both, then add the two numbers."
+++
# What a function is

## Concept

A **function** is a named recipe. You write the steps once and give them a name. After that, whenever you need those steps, you use the name, and hand it an input to work on.

Using a function is called **calling** it. In Python you call one by writing its name with the input in round brackets: `square(5)`. The function works out its answer, and the call is replaced by that answer, the value it **gives back**.

You've called functions already: `len(names)` hands `len` a list and gives back how many items it holds.

```python
def square(n):
    return n * n
```

This defines a recipe called `square`. Its input is called `n`, and it gives back `n * n`. The next lessons show how to write one.

## Example

```python
def square(n):
    return n * n

print(square(2) + square(3))
```

`square(2)` gives back 4 and `square(3)` gives back 9, so the line becomes `print(4 + 9)`. It prints **13**.

## Try it

Predict the result. This program defines a function called `double`:

```python
def double(n):
    return n * 2

print(double(3) + double(4))
```

What does it print? Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 14: `double(3)` gives back 6 and `double(4)` gives back 8, and 6 + 8 is 14. `7` is the slip of adding 3 and 4 without calling `double`; `34` reads the two inputs as text joined together. Number words (`fourteen`) pass.
