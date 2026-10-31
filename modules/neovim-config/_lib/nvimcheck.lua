-- nvimcheck: helpers for the check.lua of a nvim_config = "lesson" lesson.
-- Load it with dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua").
-- Every fail line goes through vim.json.encode, so any message is safe.
local M = {}

local finished = false

-- A check passes only once done() has printed the done line, so anything
-- that ends Neovim early fails. When a mapping or command quits Neovim
-- during the check, say so more plainly. A crash (the recipe's cquit 3)
-- exits non-zero and stays a crash. os.exit() skips this; the missing done
-- line still fails it.
vim.api.nvim_create_autocmd("VimLeavePre", {
  callback = function()
    if not finished and vim.v.exiting == 0 then
      M.fail("Neovim quit before the check finished: something in your config quits Neovim")
    end
  end,
})

-- One problem for the learner.
function M.fail(msg)
  io.stdout:write(vim.json.encode({ fail = msg }), "\n")
end

-- The error that stopped the config at start-up, as "init.lua:2: <message>",
-- or nil. Neovim still starts after one, so always look here first. Only an
-- error with a file and line counts: a silent! command also sets
-- v:errmsg, but the config carried on.
function M.start_error()
  local text = (vim.v.errmsg or ""):gsub("\r", "")
  -- Neovim 0.10 says "E5112: Error while creating lua chunk: ", later ones
  -- "E5112: Lua chunk: ". The file name ends at / or, on Windows, \.
  local first = text:match("[^\n]*"):gsub("^E%d+: [%a ]-[Ll]ua chunk: ", "")
  local at, what = first:match("^%S-([^/\\%s]+%.lua:%d+): (.*)$")
  if at then
    return at .. ": " .. (what:gsub(":$", ""))
  end
  -- A vim.cmd() error starts in Neovim's own code; the config's line is in
  -- the stack traceback.
  at = text:match("\n%s*%S-([^/\\%s]+%.lua:%d+): in ")
  what = first:match("Vim%b():E%d+:.*$") or first:match("Vim:E%d+:.*$") or first
  return at and (at .. ": " .. what) or nil
end

-- Presses keys as if typed, mappings included, and waits until they're done.
-- Insert mode is always ended afterwards, so test what the keys did.
function M.press(keys)
  vim.api.nvim_feedkeys(vim.api.nvim_replace_termcodes(keys, true, false, true), "tx", false)
end

-- Opens a new file outside the working copy holding lines (a list of text)
-- and returns its path. ext is the file's extension, "txt" by default.
function M.scratch(lines, ext)
  local path = vim.fn.tempname() .. "." .. (ext or "txt")
  vim.fn.writefile(lines, path)
  vim.cmd.edit(vim.fn.fnameescape(path))
  return path
end

-- Ends the check: prints the done line, without which the check fails,
-- then quits. Always the last line.
function M.done()
  finished = true
  io.stdout:write(vim.json.encode({ done = true }), "\n")
  vim.cmd("qall!")
end

return M
