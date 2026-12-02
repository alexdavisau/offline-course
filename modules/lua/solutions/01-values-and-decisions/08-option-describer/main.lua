-- Four of Neovim's settings, as plain variables.
local number = true
local tabstop = 4
local signcolumn = "yes"
local colorcolumn = nil

-- Print one sentence for each setting, in the same order:
if number then
  print("line numbers on")
else
  print("line numbers off")
end

print("a tab is " .. tabstop .. " columns")

if signcolumn == "yes" then
  print("sign column: always")
elseif signcolumn == "no" then
  print("sign column: never")
else
  print("sign column: when needed")
end

if colorcolumn then
  print("colour column at " .. colorcolumn)
else
  print("no colour column")
end
