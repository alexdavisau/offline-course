-- Checks the keymaps lesson: Q in Normal mode saves the file.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")

if cfg.stop_on_start_error(nc) then
  return
end
if not cfg.saves(nc, "Q") then
  local other = false
  -- Visual mode is left out: Neovim maps Q there itself.
  for _, mode in ipairs({ "i", "o", "c", "t" }) do
    if vim.fn.maparg("Q", mode) ~= "" then
      other = true
    end
  end
  if vim.fn.maparg("Q", "n") ~= "" then
    nc.fail("Q is mapped in Normal mode, but pressing it didn't save the file: a command in a mapping ends with <cr>, as you'd press Enter")
  elseif other then
    nc.fail("Q is mapped, but not in Normal mode: the first input picks the mode, and \"n\" is Normal")
  else
    nc.fail("pressing Q in Normal mode doesn't save the file yet: map Q in init.lua")
  end
end
nc.done()
