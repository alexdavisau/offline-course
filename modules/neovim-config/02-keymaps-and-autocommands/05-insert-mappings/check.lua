-- Checks the insert-mappings lesson: jk in Insert mode leaves Insert mode.
-- press() always ends Insert mode, so this tests what the keys did: after
-- "ihellojkx" a working jk leaves "hell" (x ran in Normal mode).
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")

if cfg.stop_on_start_error(nc) then
  return
end
local line = cfg.jk_line(nc)
if line ~= "hell" then
  local other = false
  for _, mode in ipairs({ "n", "v", "x", "o", "c", "t" }) do
    if vim.fn.maparg("jk", mode) ~= "" then
      other = true
    end
  end
  if vim.fn.maparg("jk", "i") ~= "" then
    nc.fail("jk is mapped in Insert mode, but typing it doesn't leave Insert mode: the action should be the Escape key, written in angle brackets")
  elseif other then
    nc.fail("jk is mapped, but not in Insert mode: the first input picks the mode")
  else
    nc.fail("typing jk in Insert mode still just types the letters: map jk in Insert mode")
  end
end
nc.done()
