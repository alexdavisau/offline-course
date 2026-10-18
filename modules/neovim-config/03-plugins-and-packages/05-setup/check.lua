-- Checks the setup lesson: greet's setup was called with greeting = "Hi" and
-- a name of the learner's own, and :Greet uses them.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")

local NUDGE = { { "'=' expected", "to call setup, put brackets straight after it, holding the table of choices" } }
if cfg.stopped(nc, NUDGE) then
  return nc.done()
end
local ok, greet = pcall(require, "greet")
if not ok then
  nc.fail("greet couldn't be loaded: press Reset to get the plugin's files back")
  return nc.done()
end
if not greet.did_setup then
  nc.fail("greet's setup hasn't run yet: call it, with brackets holding a table of choices")
  return nc.done()
end
local c = greet.config
if c.Greeting ~= nil or c.Name ~= nil then
  nc.fail("greet's choices are spelt in lower case: greeting and name")
end
if c.greeting ~= "Hi" then
  nc.fail("greeting isn't the text the task gives: check its spelling, capitals and quotes")
end
if type(c.name) ~= "string" or vim.trim(c.name) == "" then
  nc.fail("name needs to be your name, as text in quotes")
elseif c.name == "friend" then
  nc.fail("name is still greet's own default: set it to your name")
end
vim.g.greet_last = nil
local ran = pcall(vim.cmd, "Greet")
if not ran or vim.g.greet_last ~= greet.message() then
  nc.fail(":Greet doesn't work: press Reset to get the plugin's files back")
end
nc.done()
