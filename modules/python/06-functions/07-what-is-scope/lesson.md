+++
key = "what-is-scope"
work_area = "answer"

[check]
type = "answer"
expected = "10"
match = "number"
hint = "the count inside the function is its own box. Setting it doesn't touch the count outside."
+++
# Where a name lives: scope

## Concept

A name made inside a function lives only inside that function. It's created when the function is called, and it's gone when the function ends. The part of a program where a name can be used is its **scope**.

So a function has its own set of boxes. If a function stores a value in a name that also exists outside it, it makes a new box of its own with that name. The outside box is left as it was.

```python
def make_tea():
    cups = 2

make_tea()
print(cups)
```

This stops with `NameError: name 'cups' is not defined`: `cups` lived only inside `make_tea`.

To get a value out of a function, return it. That's the way in and out: parameters bring values in, and `return` hands one back.

## Example

```python
level = 1

def boost():
    level = 9
    return level

new = boost()
print(new)
print(level)
```

Output:

```
9
1
```

`boost` stored 9 in its own `level` and handed it back. The `level` outside still holds 1.

## Try it

Predict the result. After this program runs, what number is in `count`, the one outside the function?

```python
count = 10

def reset():
    count = 5
    return count

reset()
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 10: `reset` makes its own `count` and stores 5 in that one, so the `count` outside still holds 10. `5` is the slip of thinking the function changed the outside name. Number words (`ten`) pass.
