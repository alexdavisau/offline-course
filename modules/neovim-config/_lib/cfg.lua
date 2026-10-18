-- cfg: this module's own helpers for check.lua files, used beside nvimcheck.lua.
-- Load it with dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua").
-- Nothing here writes into the working copy: test files come from nc.scratch().
local M = {}

-- True when a line of the learner's init.lua matches the Lua pattern.
function M.config_has_line(pattern)
  for _, line in ipairs(vim.split(M.config_text(), "\n", { plain = true })) do
    if line:match(pattern) then
      return true
    end
  end
  return false
end

-- The learner's init.lua as text, read only to choose a message's wording.
function M.config_text()
  local path = (os.getenv("WORK_DIR") or ".") .. "/config/nvim/init.lua"
  local ok, lines = pcall(vim.fn.readfile, path)
  return ok and table.concat(lines, "\n") or ""
end

-- A short nudge for the start-up errors this module's lessons expect, or nil.
-- It names the fix, never the value.
function M.nudge(err)
  if err:find("expected number, got string", 1, true) then
    return "numbers go without quotes"
  elseif err:find("expected boolean, got string", 1, true) then
    return "true and false go without quotes"
  elseif err:find("Unknown option", 1, true) then
    return "option names are all lower case, spelt exactly as Neovim spells them"
  elseif err:find("Required: 'command' or 'callback'", 1, true) then
    return "give callback the function's name without (): with () the function runs once, straight away"
  elseif err:find("module '[^']*%.lua' not found") or err:find("module 'lua[/.][^']*' not found") then
    return "require takes just the name: no lua/ in front and no .lua at the end"
  elseif err:find("module 'greet' not found", 1, true) then
    return "greet isn't loaded yet when that line runs: load it with packadd on a line above"
  elseif err:find("E919", 1, true) then
    return "packadd can't find a plugin by that name: use the name of its folder inside opt, spelt exactly"
  elseif err:find("rhs: expected string|function, got nil", 1, true) then
    return "vim.keymap.set takes three inputs: the mode, the keys and the action"
  elseif err:find("greet.setup needs a table", 1, true) then
    return "setup takes a table of choices, written in { }"
  elseif err:find("near '", 1, true) or err:find("syntax error", 1, true) then
    return "a syntax error stops the whole file: check the brackets, quotes and commas on that line"
  end
  return nil
end

-- The message for a start-up error: Neovim's own text plus a nudge.
function M.start_message(err)
  local n = M.nudge(err)
  local where = err:match("^init%.lua:") and "Neovim stopped reading your config at " or "Neovim stopped with an error in "
  return where .. err .. (n and (" — " .. n) or "")
end

-- Stops the check with the start-up error, if there is one (always look first).
function M.stop_on_start_error(nc)
  local err = nc.start_error()
  if err then
    nc.fail(M.start_message(err))
    nc.done()
    return true
  end
  return false
end

-- Presses keys, ignoring an error the keys themselves raise (an unmapped key
-- may run a Neovim command that fails, such as Q with no recorded macro).
function M.press(nc, keys)
  vim.o.hidden = true
  pcall(nc.press, keys)
end

-- Opens a scratch file, changes it, presses keys, and says whether the file
-- on disk now holds the change.
function M.saves(nc, keys)
  vim.o.hidden = true
  local path = nc.scratch({ "before" })
  vim.api.nvim_buf_set_lines(0, 0, -1, false, { "after" })
  M.press(nc, keys)
  local ok, lines = pcall(vim.fn.readfile, path)
  return ok and lines[1] == "after"
end

-- Types "hellojk" then "x" in Insert mode on an empty line, and returns the
-- line. A working jk mapping leaves "hell": jk left Insert mode, x deleted.
function M.jk_line(nc)
  vim.o.hidden = true
  nc.scratch({ "" })
  M.press(nc, "ihellojkx")
  return vim.api.nvim_get_current_line()
end

-- Writes a scratch file whose lines end in spaces with :write, and returns
-- whether the file on disk was trimmed, and whether the buffer was.
function M.trims(nc)
  vim.o.hidden = true
  local path = nc.scratch({ "tea   ", "ok " })
  pcall(vim.cmd, "write")
  local ok, disk = pcall(vim.fn.readfile, path)
  local buf = vim.api.nvim_buf_get_lines(0, 0, -1, false)
  local on_disk = ok and #disk == 2 and disk[1] == "tea" and disk[2] == "ok"
  local in_buf = #buf == 2 and buf[1] == "tea" and buf[2] == "ok"
  return on_disk, in_buf
end

-- What's wrong with the leader for these <leader> mappings, or nil.
function M.leader_problem(keys)
  local leader = vim.g.mapleader
  for _, k in ipairs(keys) do
    if vim.fn.maparg("\\" .. k, "n") ~= "" then
      return "<leader>" .. k .. " was made before the leader was set, so it uses \\ instead of Space: set vim.g.mapleader above your mappings"
    end
  end
  if leader == "<Space>" then
    return "the leader is the text <Space>, not a space: type one space between the quotes"
  elseif leader == nil then
    return "the leader isn't set yet: set vim.g.mapleader"
  elseif leader ~= " " then
    return "the leader isn't Space yet: check what's between the quotes"
  end
  return nil
end

-- The Your config file settings that aren't right, as a list of messages.
-- Tab width is measured with strdisplaywidth and indents with >>, never by
-- pressing Tab (which writes a log file into the working copy).
function M.settings_problems(nc)
  local probs = {}
  if vim.o.number ~= true then
    table.insert(probs, "line numbers are off: set number")
  end
  if vim.o.relativenumber ~= true then
    table.insert(probs, "relative numbers are off: set relativenumber")
  end
  vim.o.hidden = true
  nc.scratch({ "x" })
  if vim.fn.strdisplaywidth("\t") ~= 4 then
    table.insert(probs, "a tab isn't 4 columns wide: check tabstop")
  end
  M.press(nc, ">>")
  local line = vim.api.nvim_get_current_line()
  if line:find("\t", 1, true) then
    table.insert(probs, "an indent is still a tab character, not spaces: turn on expandtab")
  elseif line ~= "    x" then
    table.insert(probs, "an indent isn't 4 columns wide: check shiftwidth")
  end
  local sc = vim.o.signcolumn
  if not (sc == "yes" or sc:match("^yes:%d$")) then
    if sc == "auto" and M.config_text():find("signcolumn", 1, true) then
      table.insert(probs, "signcolumn is still auto: text needs quotes")
    elseif sc == "auto" then
      table.insert(probs, "the sign column isn't always shown yet: set signcolumn")
    else
      table.insert(probs, "signcolumn isn't the value the task gives")
    end
  end
  return probs
end

-- The scripts Neovim has run whose path matches a Lua pattern.
function M.scripts_matching(pattern)
  local found = {}
  for _, s in ipairs(vim.fn.getscriptinfo()) do
    if s.name:match(pattern) then
      table.insert(found, s.name)
    end
  end
  return found
end

return M
