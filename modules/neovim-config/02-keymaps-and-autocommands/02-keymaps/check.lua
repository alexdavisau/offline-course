-- Checks the keymaps lesson: Q in Normal mode saves the file.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local hints = dofile(os.getenv("MODULE_DIR") .. "/_lib/hints.lua")

local err = nc.start_error()
if err then
  nc.fail(hints.start_message(err))
  return nc.done()
end

-- A scratch file, changed but not saved; then Q is pressed.
local path = nc.scratch({ "before" })
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "after" })
pcall(nc.press, "Q")
local on_disk = vim.fn.readfile(path)[1]

if on_disk ~= "after" then
  if vim.fn.maparg("Q", "n") == "" and vim.fn.maparg("Q", "i") ~= "" then
    nc.fail("your Q mapping is for Insert mode: the task needs Normal mode, \"n\"")
  elseif vim.fn.maparg("Q", "n") == "" then
    nc.fail("pressing Q in Normal mode doesn't save the file yet: map Q with vim.keymap.set")
  else
    nc.fail("Q is mapped in Normal mode, but pressing it didn't save the file: a command needs <cr> at its end, to press Enter")
  end
end
nc.done()
