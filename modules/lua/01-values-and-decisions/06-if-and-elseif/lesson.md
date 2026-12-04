+++
key = "if-and-elseif"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Making decisions: if

## Concept

`if` runs some lines only when a test is true:

```lua
if temp > 30 then
  print("hot")
elseif temp > 15 then
  print("mild")
else
  print("cold")
end
```

Lua tries the tests in order, runs the lines under the first one that's true, then carries on after `end`. `elseif` and `else` are optional; `end` is not.

A test compares two values:

| Test | True when |
| --- | --- |
| `a == b` | they're equal |
| `a ~= b` | they're not equal |
| `<` `>` `<=` `>=` | less, more, at most, at least |

One `=` stores a value; two compare. Strings compare exactly, so `"Yes" == "yes"` is false.

## Example

```lua
local fuel = 40
if fuel == 0 then
  print("empty")
elseif fuel < 50 then
  print("low")
else
  print("fine")
end
```

Output:

```
low
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

Neovim's `signcolumn` setting is a string. `main.lua` stores one in `signcolumn`. Below it, print one line:

- `always` when it's `"yes"`;
- `never` when it's `"no"`;
- `when needed` for any other value.

The check also tries `"no"`, `"auto"` and `"number"`.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

Compare with `==`, and put the value you compare with in quotes. "Any other value" is the job of `else`.

## Check

`main.lua` must print exactly one line, `always`, for `"yes"`. The check runs copies with `"no"` (`never`), `"auto"` and `"number"` (`when needed` for both).
