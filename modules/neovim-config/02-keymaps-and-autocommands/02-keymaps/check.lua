-- Checks the keymaps lesson: Q in Normal mode saves the file.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")

if cfg.stopped(nc) then
  return nc.done()
end
if not cfg.keys_save(nc, "Q") then
  local rhs = vim.fn.maparg("Q", "n")
  if rhs == "" and cfg.mapped("Q", "i") then
    nc.fail("your Q mapping is for Insert mode: Normal mode is \"n\"")
  elseif rhs == "" then
    nc.fail("Q isn't mapped in Normal mode yet")
  elseif rhs:match("^:") and not rhs:lower():find("<cr>", 1, true) then
    nc.fail("Q starts the command but never presses Enter: end the action with <cr>")
  else
    nc.fail("pressing Q in Normal mode didn't save the file: check the command in the action")
  end
end
nc.done()
