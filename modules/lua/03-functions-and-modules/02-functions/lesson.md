+++
key = "functions"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Writing a function

## Concept

A function you write looks like this:

```lua
local function greeting(name, time)
  return "Good " .. time .. ", " .. name
end
```

- `local function`, then its name, then the parameters in brackets, with commas between them;
- the lines it runs;
- `end`.

A call passes values in the same order as the parameters: `greeting("Mia", "night")` gives `"Good night, Mia"`.

`return` and `print` are different. `return` hands the value back to the code that called the function, which can store it, join it or print it. `print` only shows it, and the call itself then gives `nil`. A function that should **give** a value uses `return`.

A function with no `return` gives `nil`, and a parameter the call leaves out is `nil` too.

## Example

```lua
local function label(item, price)
  return item .. ": $" .. price
end
print(label("tea", 4))
print(label("cake", 6))
```

Output:

```
tea: $4
cake: $6
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

`main.lua` calls a function, `describe`, that doesn't exist yet. Write it above the calls: it takes a setting's name and its value, and **returns** the text `name = value`, so `describe("wrap", false)` returns `"wrap = false"`.

For the starter calls, **Run** should print:

```
tabstop = 4
wrap = false
```

Press **Run**, then **Check**. The check also calls `describe` with other values. Press **Reset** to go back to the starting file.

## Hint

The value may be `true` or `false`, which needs `tostring` before it can join.

## Check

`main.lua` must run and print the two lines above. The check then calls `describe("number", true)` and `describe("shiftwidth", 2)` itself, and each must return the text (`number = true`, `shiftwidth = 2`), not print it.
