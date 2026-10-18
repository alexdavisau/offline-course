-- hints: a plain fix for the start-up errors learners meet most in this module.
-- Load it with dofile(os.getenv("MODULE_DIR") .. "/_lib/hints.lua").
-- start_message(err) turns nvimcheck's start_error() text into a fail message
-- that says where Neovim stopped and, when it can, what usually fixes it.
local M = {}

local fixes = {
  { "unfinished string", "a quote is opened but never closed" },
  { "expected %(to close", "a bracket or quote is opened but never closed" },
  { "expected number, got string", "a number goes without quotes" },
  { "expected boolean, got string", "true and false go without quotes" },
  { "expected string, got", "text goes in quotes" },
  { "Unknown option", "option names are lowercase, spelt exactly as Neovim spells them" },
  { "Required: 'command' or 'callback'", "give callback a function: its name, without () after it, made above this line" },
  { "module 'greet' not found", "greet lives in opt/, so load it with packadd before the line that uses it" },
  { "module '.-' not found", "require loads lua/<name>.lua from the config folder: check that file exists, and give require the name alone, with no lua/ and no .lua" },
  { "E919", "check the name after packadd: it's the plugin folder's name, spelt exactly" },
  { "syntax error", "look for a missing quote, bracket or comma on that line" },
  { "expected near", "look for a missing quote, bracket or = on that line, or a function named without ()" },
  { "unexpected symbol", "look for a missing quote, bracket or comma on that line" },
}

function M.start_message(err)
  local msg = "Neovim stopped reading your config at " .. err
  for _, f in ipairs(fixes) do
    if err:find(f[1]) then
      return msg .. " — " .. f[2]
    end
  end
  return msg
end

return M
