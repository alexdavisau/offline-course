+++
key = "pcall"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Catching errors: pcall

## Concept

`error("message")` stops the program, the way a mistake does, with that message. Code uses it to refuse bad input. `error("message", 0)` leaves out the `file:line:` that Lua would put in front.

`pcall` runs a function and **catches** an error instead of stopping. Give it the function, then the values to pass in:

```lua
local ok, result = pcall(half, 10)
```

It returns two things:

- `true`, then what the function returned, when it worked;
- `false`, then the error's message, when it stopped with an error.

So `ok` says which happened, and `result` holds either the answer or the message. The program carries on after `pcall` either way.

## Example

```lua
local function half(n)
  if type(n) ~= "number" then
    error("not a number", 0)
  end
  return n / 2
end
print(pcall(half, 10))
print(pcall(half, "ten"))
```

`type(n)` gives a value's kind as text: `"number"`, `"string"`, `"table"`, and so on. Output:

```
true 5
false not a number
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

`main.lua` has a ready-made function, `check_tabstop`, which stops with an error when a value isn't a good tab width, and a list of values to try. Below them, call it through `pcall` for each value, and print one line per value:

- `4: ok` when it works;
- `0: ` then the error's message when it doesn't.

For the starter list, **Run** should print:

```
4: ok
0: tabstop must be from 1 to 16
eight: tabstop must be a number
```

The check also tries another list. Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

Loop over `values` with `ipairs`, and pass `check_tabstop` and the value to `pcall` separately: `pcall(check_tabstop(v))` would call it first, outside `pcall`.

## Check

`main.lua` must print the three lines above. A copy whose list is `8, 99, 16` must print `8: ok`, `99: tabstop must be from 1 to 16` and `16: ok`.
