-- cfg: shared wording for this module's lesson-mode checks.
-- Load it with dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua"), after nvimcheck.
local M = {}

-- Nudges added after Neovim's own start-up message: { text to find, nudge }.
-- The text is found as plain text, never as a pattern.
local NUDGES = {
  { "expected number, got string", "a number goes without quotes" },
  { "expected boolean, got string", "true and false go without quotes" },
  { "Unknown option", "option names are all lower case: check the spelling" },
  { "Required: 'command' or 'callback'", "give callback the function's name without (), so Neovim can call it later" },
  { "E919", "the name after packadd is the plugin's folder name under opt/: check the spelling" },
}

-- Turns start_error()'s "init.lua:2: message" into a sentence for the learner,
-- with a nudge when the message is one this module knows. extra is an optional
-- list of { text, nudge } tried before the shared ones.
function M.describe(err, extra)
  local file, line, what = err:match("^(.-%.lua):(%d+): (.*)$")
  if not file then
    file, line, what = "your config", "?", err
  end
  -- Neovim's own message, up to the first line break.
  what = what:match("[^\r\n]*")
  -- An error inside a file that this one loaded (require("settings")) names
  -- that file too: report the innermost file and line.
  while true do
    local f, l, w = what:match("^.-([^/\\%s]+%.lua):(%d+): (.*)$")
    if not f then
      break
    end
    file, line, what = f, l, w
  end
  local nudge
  for _, list in ipairs({ extra or {}, NUDGES }) do
    for _, pair in ipairs(list) do
      if not nudge and what:find(pair[1], 1, true) then
        nudge = pair[2]
      end
    end
  end
  local msg = "Neovim stopped reading " .. file .. " at line " .. line .. ": " .. what
  if nudge then
    msg = msg .. " (" .. nudge .. ")"
  end
  return msg
end

-- Reports a start-up error, if there is one, and returns true when it did.
function M.stopped(nc, extra)
  local err = nc.start_error()
  if err then
    nc.fail(M.describe(err, extra))
    return true
  end
  return false
end

-- Reads a file of the working copy as one string, or "" when it's missing.
-- Only ever used to choose the wording of a message, never to pass.
function M.read(rel)
  local path = os.getenv("WORK_DIR") .. "/" .. rel
  if vim.fn.filereadable(path) == 0 then
    return ""
  end
  return table.concat(vim.fn.readfile(path), "\n")
end

-- The working copy's init.lua with its -- comments removed, for wording only.
function M.init_code()
  local out = {}
  for line in (M.read("config/nvim/init.lua") .. "\n"):gmatch("([^\n]*)\n") do
    out[#out + 1] = (line:gsub("%-%-.*$", ""))
  end
  return table.concat(out, "\n")
end

-- True when the normal-mode mapping for keys exists (Visual-mode defaults ignored).
function M.mapped(keys, mode)
  return vim.fn.maparg(keys, mode) ~= ""
end

-- Presses keys in a fresh scratch file holding lines, and returns the
-- buffer's lines afterwards.
function M.lines_after(nc, lines, keys)
  nc.scratch(lines)
  nc.press(keys)
  return vim.api.nvim_buf_get_lines(0, 0, -1, false)
end

-- Saves through keys: a changed scratch file, the keys pressed, then the file
-- read back from disk. Returns true when the change reached the disk.
function M.keys_save(nc, keys)
  local path = nc.scratch({ "before" })
  vim.api.nvim_buf_set_lines(0, 0, -1, false, { "after" })
  nc.press(keys)
  -- A mapping that leaves a command line half typed: clear it.
  nc.press("<Esc>")
  local on_disk = vim.fn.readfile(path)
  vim.cmd("silent! bwipeout!")
  return on_disk[1] == "after"
end

-- jk test: returns the line left by typing ihellojkx (F15b).
function M.jk_line(nc)
  local lines = M.lines_after(nc, { "" }, "ihellojkx")
  vim.cmd("silent! bwipeout!")
  return lines[1]
end

-- Trim test: a new file (outside the working copy) gets lines with spaces at
-- their ends, typed into the buffer rather than read from disk, so only a
-- write event can trim them. Then :write. Returns whether the write worked,
-- the lines on disk and the lines in the buffer.
function M.trim_result()
  local path = vim.fn.tempname() .. ".txt"
  vim.cmd.edit(vim.fn.fnameescape(path))
  vim.api.nvim_buf_set_lines(0, 0, -1, false, { "tea  ", "ok " })
  local ok = pcall(vim.cmd.write)
  local disk = vim.fn.readfile(path)
  local buf = vim.api.nvim_buf_get_lines(0, 0, -1, false)
  vim.cmd("silent! bwipeout!")
  return ok, disk, buf
end

return M
