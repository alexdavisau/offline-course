+++
key = "what-is-a-class"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "each object made from the class has its own visits. Adding to one doesn't change the other."
+++
# What a class is

## Concept

A **class** is a new type that you define: a design for objects that belong together. Each **object** made from it (an **instance**) carries its own data, in **attributes**, and the class gives them all the same behaviour.

You've used classes all along: `str`, `list` and `dict` are classes, `"hi"` is an instance of `str`, and `.upper()` is behaviour every `str` shares. `Counter` from the standard library is a class, and so is the `TestCase` your tests were built on.

Defining your own lets one value hold several related facts (a member's name and their visits) and the code that works on them, instead of keeping them in parallel lists or a dict with keys you have to remember.

## Example

```python
class Dog:
    def __init__(self, name):
        self.name = name
        self.tricks = []

rex = Dog("Rex")
fido = Dog("Fido")
rex.tricks.append("sit")
print(rex.tricks, fido.tricks)
```

Output:

```
['sit'] []
```

`Dog("Rex")` makes a new object; `rex.tricks` and `fido.tricks` are separate lists.

## Try it

```python
class Member:
    def __init__(self, name):
        self.name = name
        self.visits = 0

ana = Member("Ana")
ben = Member("Ben")
ana.visits = ana.visits + 2
ben.visits = ben.visits + 1
ana.visits = ana.visits + 1
print(ana.visits)
```

What does it print? Type the whole number, then press **Check**. Press **Reset** to clear your answer.

## Check

It prints `3`: Ana's visits go 0, 2, then 3. Ben's one visit is in his own object, so it doesn't count towards Ana's.
