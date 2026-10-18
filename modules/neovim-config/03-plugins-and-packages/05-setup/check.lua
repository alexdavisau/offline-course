-- Checks the setup lesson: greet was set up with greeting "Hi" and a name of
-- the learner's own, and :Greet says it.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")

local err = nc.start_error()
if err then
  local msg = cfg.start_message(err)
  if err:find("near '", 1, true) and cfg.config_has_line("%.setup%s*$") then
    msg = msg .. "; setup is a function, so call it with brackets: setup({ … })"
  end
  nc.fail(msg)
  return nc.done()
end
local ok, greet = pcall(require, "greet")
if not ok then
  nc.fail("greet couldn't be loaded: keep its files as the starter has them")
  return nc.done()
end
local c = greet.config or {}
if not greet.did_setup then
  nc.fail("greet isn't set up yet: call its setup function, with brackets and a table of choices")
elseif c.Greeting ~= nil or c.Name ~= nil or c.GREETING ~= nil or c.NAME ~= nil then
  nc.fail("a choice name has capitals: greet's choices are greeting and name, all lower case")
else
  if c.greeting ~= "Hi" then
    nc.fail("the greeting isn't the one the task gives: check what greeting is set to")
  end
  if type(c.name) ~= "string" or c.name == "friend" or vim.trim(c.name) == "" then
    nc.fail("set name to your own name, as text in quotes")
  end
  if c.greeting == "Hi" and type(c.name) == "string" then
    vim.g.greet_last = nil
    pcall(vim.cmd, "Greet")
    if vim.g.greet_last ~= "Hi, " .. c.name .. "!" then
      nc.fail(":Greet doesn't say the greeting yet: keep greet's files as the starter has them")
    end
  end
end
nc.done()
