+++
key = "maps"
work_area = "editor"
editable = ["main.lua"]

[check]
type = "command"
run = ["nvim", "--clean", "-l", "$LESSON_DIR/check.lua"]
timeout_secs = 10

[run]
cmd = ["nvim", "--clean", "-l", "main.lua"]
+++
# Maps: values by name

## Concept

A map keeps each value under a name. A dot reads one, and storing into a name changes it, or adds it if it isn't there yet:

```lua
local car = { colour = "red", doors = 4 }
car.doors = 2
car.seats = 4
```

Now `car` holds three names. Storing `nil` under a name removes it. A table isn't copied when you store it under a second name: after `local van = car`, both names lead to the same table.

`car.doors` is a short way to write `car["doors"]`. The long way, with square brackets, takes any value that works out to a string, so the name can come from a variable:

```lua
local which = "colour"
print(car[which])
```

This shows `red`. Without quotes or a variable, `car[colour]` would look for a variable called `colour`.

## Example

```lua
local bag = { apples = 3 }
bag.pears = 5
local kind = "apples"
print(bag[kind])
print(bag.pears)
```

Output:

```
3
5
```

Copy it into the editor and press **Run** to see it for yourself.

## Try it

`main.lua` has a map, `opts`, and a variable `name` holding the name of one key. Below them:

1. store `4` under `tabstop` in `opts`;
2. add the key `wrap` with the value `false`;
3. print the value stored under the key whose name is in `name`;
4. print `opts.wrap`.

For the starter, **Run** should print `4` then `false`. The check also runs a copy with `name` set to `"number"`.

Press **Run**, then **Check**. Press **Reset** to go back to the starting file.

## Hint

For step 3, the key's name is in a variable, so use square brackets with the variable inside, and no quotes.

## Check

After `main.lua` runs, `opts` must hold `tabstop = 4`, `wrap = false` and still `number = true`, and the file must print `4` then `false`. A copy with `local name = "number"` must print `true` then `false`, so step 3 must read through `name`.
