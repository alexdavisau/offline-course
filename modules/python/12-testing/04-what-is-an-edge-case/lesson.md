+++
key = "what-is-an-edge-case"
work_area = "answer"

[check]
type = "answer"
expected = '''(?i)\s*zero\s*division\s*error\s*'''
match = "regex"
hint = "an empty list has nothing to add up and nothing to count. What is 0 divided by 0?"
+++
# What an edge case is

## Concept

Most bugs don't hide in ordinary examples. They hide at the **edges**: the smallest and largest values a function accepts, and the places where its behaviour changes.

When you choose tests, ask what's at the edge:

- **empty**: an empty list, an empty string, a file with only its header;
- **one**: a list of one item, a single word;
- **zero, and the numbers either side of a limit**: 0 people, a total of exactly 1000 when the rule is "1000 or more";
- **odd shapes**: capitals, extra spaces, a name with a hyphen.

A function doesn't have to accept every edge. Sometimes the right behaviour is to refuse, with a clear error. But you should decide what happens, and write a test that shows it.

## Example

```python
def last_word(text):
    return text.split()[-1]

print(last_word("full stop"))
print(last_word(""))
```

The first call prints `stop`. The second stops with `IndexError: list index out of range`: an empty string splits into an empty list, which has no last item. Nobody decided what an empty string should give.

## Try it

This function works out an average:

```python
def average(values):
    return sum(values) / len(values)
```

`average([4, 8])` is `6.0`. What kind of error does `average([])` stop with? Type its name, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer is `ZeroDivisionError`: the sum of an empty list is 0 and its length is 0, and dividing by 0 raises it. A test with an empty list finds this before anyone else does.
