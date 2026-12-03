+++
key = "closures"
work_area = "answer"

[check]
type = "answer"
expected = "14"
match = "number"
hint = "each call of make_adder makes its own total; by2 has been called twice by the last line, and so has by5."
+++
# Functions that remember: closures

## Concept

A function is a value, like a number or a table. `function(…) … end` with no name makes one, which you can store or return.

A function made inside another function can use the outer one's local variables and parameters, and it **keeps** them, even after the outer function has returned. Such a function is called a **closure**:

```lua
local function counter()
  local count = 0
  return function()
    count = count + 1
    return count
  end
end
```

`local tick = counter()` gives a new function. `tick()` gives 1, then 2, then 3: `count` lives on between calls.

Each call of `counter()` makes a fresh `count`, so two counters never share one.

## Example

```lua
local a = counter()
local b = counter()
a()
a()
print(a() + b())
```

`a` has counted to 3 and `b` to 1, so this shows **4**.

## Try it

Predict the result. What does the last line show?

```lua
local function make_adder(step)
  local total = 0
  return function()
    total = total + step
    return total
  end
end
local by2 = make_adder(2)
local by5 = make_adder(5)
by2()
by5()
print(by2() + by5())
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 14: by the last line `by2` has counted 2, 4 and `by5` 5, 10, so 4 + 10.
