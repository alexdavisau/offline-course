-- Checks the setup lesson: greet set up with greeting "Hi" and a real name.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local hints = dofile(os.getenv("MODULE_DIR") .. "/_lib/hints.lua")
local gc = dofile(os.getenv("MODULE_DIR") .. "/_lib/greetcheck.lua")

local err = nc.start_error()
if err then
  nc.fail(hints.start_message(err))
  return nc.done()
end

local fails = gc.set_up("Hi")
for _, msg in ipairs(fails) do
  nc.fail(msg)
end
if #fails == 0 then
  local msg = gc.greets()
  if msg then nc.fail(msg) end
end
nc.done()
