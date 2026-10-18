+++
key = "lua-tables"
work_area = "answer"

[check]
type = "answer"
expected = "80"
match = "number"
hint = "read the value from the table, work out the right-hand side, then store it back."
+++
# Tables in Lua

## Concept

A **table** holds several named values, written in curly brackets:

```lua
local car = { seats = 5, colour = "red" }
```

A dot reads one of them: `car.seats` is 5. A dot also changes one: `car.seats = 4` stores 4 in `seats`, inside `car`.

A table can hold other tables. Neovim gives every config a table called `vim`, and inside it are more tables. `vim.o` is the table of Neovim's options, so `vim.o.wrap` means `wrap`, inside `o`, inside `vim`. Read the dots from the left: each one goes one table deeper.

## Example

```lua
local box = { pens = 6 }
box.pens = box.pens + 1
print(box.pens)
```

`box.pens` starts at 6. Line 2 works out `6 + 1` and stores 7 back in it. `print` shows **7**.

## Try it

Predict the result. What does the last line show?

```lua
local lamp = { watts = 40 }
lamp.watts = lamp.watts * 2
print(lamp.watts)
```

`*` multiplies. Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 80. 40 (the value before the change) and 42 fail.
