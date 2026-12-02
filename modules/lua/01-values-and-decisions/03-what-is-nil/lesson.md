+++
key = "what-is-nil"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "a capital letter makes a different name, and storing nil empties a variable."
+++
# Nothing at all: nil

## Concept

`nil` is Lua's value for "nothing here". A variable made with `local` and no `=` holds `nil`:

```lua
local answer
print(answer)
```

This shows `nil`.

So does a name that was never given a value at all. Lua doesn't stop when you read one: a misspelt name is just another name with nothing in it, so it quietly gives `nil` too. That makes a typo easy to miss.

Storing `nil` empties a variable: after `answer = nil`, it holds nothing again.

## Example

```lua
local fruit = "pear"
local snack
print(fruit)
print(snack)
print(frut)
```

Output:

```
pear
nil
nil
```

`snack` was made with no value, and `frut` is a misspelling of `fruit`. Two of the three lines show `nil`.

## Try it

Predict the result. How many of the four lines this prints show `nil`?

```lua
local mode = "dark"
local level = 3
local size
level = nil
print(mode)
print(level)
print(size)
print(Mode)
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3: `level` was emptied, `size` never had a value, and `Mode` is a different name from `mode`.
