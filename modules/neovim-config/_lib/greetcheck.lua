-- greetcheck: tests that greet was set up with the greeting a task asks for
-- and the learner's own name. Load it with
-- dofile(os.getenv("MODULE_DIR") .. "/_lib/greetcheck.lua").
local M = {}

-- Returns a list of fail messages; empty when greet is set up with
-- greeting `want` and a real name.
function M.set_up(want)
  local ok, greet = pcall(require, "greet")
  if not ok then
    return { "greet isn't on the runtime path: has it been loaded?" }
  end
  if not greet.did_setup then
    return { "greet's setup hasn't run yet: call require(\"greet\").setup with a table of choices" }
  end
  local f = {}
  local c = greet.config
  if c.greeting ~= want then
    if c.Greeting ~= nil or c.GREETING ~= nil then
      table.insert(f, "greet has no choice called Greeting: its choice names are lowercase")
    else
      table.insert(f, "the greeting isn't the one the task asks for yet: check the text and its capitals")
    end
  end
  if type(c.name) ~= "string" or vim.trim(c.name) == "" or c.name == "friend" then
    table.insert(f, "greet still uses its own name for you: set name to your name, as text in quotes")
  end
  return f
end

-- Runs :Greet and returns a fail message, or nil when it said hello.
function M.greets()
  local greet = require("greet")
  vim.g.greet_last = nil
  local ok = pcall(vim.cmd, "Greet")
  if not ok or vim.g.greet_last ~= greet.message() then
    return ":Greet didn't say hello: is greet's plugin/ file loaded?"
  end
  return nil
end

return M
