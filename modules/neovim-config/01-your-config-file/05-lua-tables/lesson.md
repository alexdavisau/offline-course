+++
key = "lua-tables"
work_area = "answer"

[check]
type = "answer"
expected = "80"
match = "number"
hint = "the right-hand side reads the old value first, then the result is stored back."
+++
# Tables in Lua

## Concept

A **table** holds several named values together, in curly brackets:

```lua
local box = { width = 3, colour = "red" }
```

`box.width` reads the value called `width` inside `box`, so it's 3. You can change one the same way: `box.width = 5`.

A table can hold other tables. Neovim gives every config a table called `vim`, which holds tables such as `vim.o` (Neovim's **options**, its settings). So `vim.o.wrap` means: the value `wrap`, inside the table `o`, inside the table `vim`.

## Example

```lua
local bag = { apples = 3 }
bag.apples = bag.apples + 4
print(bag.apples)
```

`bag.apples` starts at 3; line 2 works out 3 + 4 and stores 7 back in it. `print` shows **7**.

## Try it

Predict the result:

```lua
local lamp = { watts = 40 }
lamp.watts = lamp.watts * 2
print(lamp.watts)
```

What does `print(lamp.watts)` show? Type a whole number in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Hint

`*` multiplies. Read the old value, work out the right-hand side, then store it.

## Check

The answer must be the number 80. 40 (the old value) and 42 (adding instead of multiplying) fail.
