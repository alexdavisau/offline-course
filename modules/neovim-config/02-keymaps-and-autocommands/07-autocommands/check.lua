-- Checks the autocommands lesson: trailing spaces are trimmed on disk
-- when a file is written.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local hints = dofile(os.getenv("MODULE_DIR") .. "/_lib/hints.lua")

local err = nc.start_error()
if err then
  nc.fail(hints.start_message(err))
  return nc.done()
end

local path = nc.scratch({ "one  ", "two\t", "three" })
local ok = pcall(vim.cmd.write)
local disk = vim.fn.readfile(path)
local buffer = vim.api.nvim_buf_get_lines(0, 0, -1, false)
local want = { "one", "two", "three" }

if not ok then
  nc.fail("writing a file with :write failed once your config had loaded: check what your autocommand runs")
elseif not vim.deep_equal(disk, want) then
  if vim.deep_equal(buffer, want) then
    nc.fail("the file on disk still has its trailing spaces: they were trimmed after it was written, so use the event just before a write")
  else
    nc.fail("nothing trimmed the trailing spaces when the file was written: run trim_spaces from an autocommand on the event just before a write")
  end
end
nc.done()
