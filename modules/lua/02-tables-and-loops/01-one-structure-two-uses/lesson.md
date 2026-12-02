+++
key = "one-structure-two-uses"
work_area = "answer"

[check]
type = "answer"
expected = "glue"
match = "case_insensitive"
hint = "Lua counts a list's items from 1, not from 0."
+++
# One structure, two uses: tables

## Concept

Lua has one way to keep many values together: the **table**. Curly brackets make one, and each value in it sits under a **key**.

Written with no keys, the values are numbered for you, from **1**:

```lua
local colours = { "red", "green" }
```

`colours[1]` is `"red"`. A table used like this is a **list**.

Written with names, each value sits under its name:

```lua
local pet = { name = "Rex", legs = 4 }
```

`pet.legs` is `4`. A table used like this is a **map**.

It's the same structure both ways, and one table can hold both kinds of key. Reading a key that isn't there gives `nil`.

## Example

```lua
local t = { "x", "y", size = 2 }
print(t[1])
print(t.size)
print(t[3])
```

Output:

```
x
2
nil
```

`t[3]` is `nil`: only two values were numbered.

## Try it

Predict the result. What does this print?

```lua
local box = { "pen", "ruler", "glue", lid = "blue" }
print(box[3])
```

Type the word in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be `glue` (any capitals): the list's values are numbered from 1, so `box[3]` is the third.
