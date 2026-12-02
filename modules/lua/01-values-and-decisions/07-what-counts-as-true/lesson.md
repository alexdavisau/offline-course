+++
key = "what-counts-as-true"
work_area = "answer"

[check]
type = "answer"
expected = "3"
match = "number"
hint = "only false and nil count as false; 0 and the empty string count as true."
+++
# What counts as true

## Concept

An `if` test doesn't have to be a comparison. Any value can go there:

```lua
if name then
  print("has a name")
end
```

Lua's rule is short: **only `false` and `nil` count as false**. Every other value counts as true, `0` and the empty string `""` included. Some other languages treat 0 and `""` as false; Lua doesn't.

So `if name then` asks "does `name` hold anything?", and its lines are skipped when `name` is `nil`.

`not` turns true into false and false into true, by the same rule: `not nil` is `true`, and `not 0` is `false`.

## Example

```lua
local a = 5
local b = false
local c
if a then print("a") end
if b then print("b") end
if c then print("c") end
```

Only `a` holds a value that counts as true, so this prints **one** line: `a`.

## Try it

Predict the result. How many lines does this print?

```lua
local count = 0
local label = ""
local ready = false
local spare
local flag = not spare
if count then print("count") end
if label then print("label") end
if ready then print("ready") end
if spare then print("spare") end
if flag then print("flag") end
```

Type the number (a whole number) in the answer box, then press **Check**. Press **Reset** to clear your answer.

## Check

The answer must be the number 3: `count`, `label` and `flag` print; `ready` is `false` and `spare` is `nil`.
