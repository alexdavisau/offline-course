+++
key = "what-uniq-needs"
revision = 1
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "uniq only joins a repeat that comes straight after the same line."
+++
# uniq only sees neighbours

## Concept

`uniq` drops repeated lines, but only repeats that are **next to each other**. It compares each line with the one just before it, and nothing further back.

So on its own it misses a repeat that comes back later. Sorting first puts every copy of a line together, which is why you'll nearly always see the two together:

```
$ sort colours.txt | uniq
```

Its option `-c` (count) puts in front of each line how many copies of it there were in a row. After `sort`, that's how many in the whole file: next lesson.

## Example

`uniq` on these three lines:

```
x
y
y
```

The two `y` lines are neighbours, so they join, and **2** lines come out: `x` and `y`.

## Try it

`uniq` is given these four lines, in this order, with no `sort` first:

```
a
a
b
a
```

How many lines come out? Type the number (a whole number), then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3: `a` (the first two joined), `b`, then `a` again, because the last `a` isn't next to the others. `2` is what `sort | uniq` would give.
