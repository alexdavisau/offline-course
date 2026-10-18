-- Checks the insert-mappings lesson: typing jk in Insert mode leaves it.
-- press() always ends Insert mode afterwards, so test what the keys did:
-- after ihellojkx a working jk leaves "hell" (x ran in Normal mode).
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local hints = dofile(os.getenv("MODULE_DIR") .. "/_lib/hints.lua")

local err = nc.start_error()
if err then
  nc.fail(hints.start_message(err))
  return nc.done()
end

nc.scratch({ "" })
pcall(nc.press, "ihellojkx")
local line = vim.api.nvim_get_current_line()
if line ~= "hell" then
  if line == "hellojkx" then
    if vim.fn.maparg("jk", "n") ~= "" then
      nc.fail("typing jk while in Insert mode still types jk: your mapping is for Normal mode, but it must work in Insert mode")
    else
      nc.fail("typing jk while in Insert mode still types jk: map jk for Insert mode")
    end
  else
    nc.fail("typing jk in Insert mode doesn't leave Insert mode yet: the action is the Escape key, written in angle brackets")
  end
end
nc.done()
