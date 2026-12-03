+++
key = "what-is-a-function"
work_area = "answer"

[check]
type = "answer"
expected = "24"
match = "number"
hint = "work out a first, then use it as the second value in the last call."
+++
# What a function is

## Concept

A **function** is a named piece of code you can run as often as you like. Running it is **calling** it: its name, then brackets.

```lua
local function double(n)
  return n * 2
end
```

`n` is a **parameter**: a name for the value the call passes in. `double(5)` runs the lines with `n` set to 5. A function can take several, with commas between them, and a call passes its values in the same order.

`return` hands a value back to wherever the call was, and ends the function there. So `double(5)` works out to 10, and can sit anywhere a value can: `print(double(5) + 1)` shows 11.

The lines inside a function don't run when Lua reads them, only when it's called. `print` and `math.floor` are functions too, ones Lua already has.

## Example

```lua
local function double(n)
  return n * 2
end
local x = double(3)
print(double(x))
```

`x` is 6, and `double(6)` is 12, so this shows **12**.

## Try it

Predict the result. What does the last line show?

```lua
local function area(w, h)
  return w * h
end
local a = area(3, 4)
print(area(2, a))
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 24: `a` is 12, and `area(2, 12)` is 24.
