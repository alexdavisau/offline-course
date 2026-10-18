+++
key = "lua-tables"
work_area = "answer"

[check]
type = "answer"
expected = "80"
match = "number"
hint = "the lamp.watts after the = reads the value stored on the first line."
+++
# Tables in Lua

## Concept

A **table** holds several named values together, between curly brackets:

```lua
local box = { size = 3, colour = "red" }
```

`box.size` reads the value called `size` inside `box` (3). Storing into it changes just that value:

```lua
box.size = 5
```

Now `box.size` is 5, and `box.colour` is still `"red"`.

A table can hold other tables. Neovim gives every config a ready-made table called `vim`, full of tables. One of them, `vim.o`, holds Neovim's settings, its **options**. So `vim.o.wrap` means `wrap`, inside `o`, inside `vim`. Read the dots from left to right, one table at a time.

## Example

```lua
local jar = { beans = 10 }
jar.beans = jar.beans + 5
print(jar.beans)
```

The right-hand side reads the old value, 10, and adds 5. `print` shows **15**.

## Try it

Predict the result. What does the last line show?

```lua
local lamp = { watts = 40 }
lamp.watts = lamp.watts * 2
print(lamp.watts)
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 80.
