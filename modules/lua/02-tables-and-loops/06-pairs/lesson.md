+++
key = "pairs"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Looping over a map: pairs

## Concept

`ipairs` walks only the numbered part of a table. `pairs` walks every key, names included:

```lua
for key, value in pairs(prices) do
  print(key .. " costs " .. value)
end
```

Each time round, `key` holds a key and `value` the value under it. When you need only the keys, leave the second name out: `for key in pairs(prices) do`.

**The order isn't fixed.** A map keeps no order, so `pairs` may visit the keys in any order, and the order can change from one Neovim version or run to the next. Never rely on it; the next lesson shows how to put keys in order.

## Example

```lua
local stock = { tea = 3, milk = 1 }
for item, count in pairs(stock) do
  print(item .. ": " .. count)
end
```

Output, in one possible order:

```
milk: 1
tea: 3
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

`main.lua` has a map of three settings. Below it, print one line per setting in the form `name = value`:

```
number = true
tabstop = 4
signcolumn = yes
```

Any order passes. Loop over the map: the check also runs a copy with another setting added.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

One of the values is `true`, which can't join with `..` until it's turned into text.

## Check

`main.lua` must print the three lines above, in any order, and nothing else. A copy with `wrap = false` added to the map must print a fourth line, `wrap = false`.
