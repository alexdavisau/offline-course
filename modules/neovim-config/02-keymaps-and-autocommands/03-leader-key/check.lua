-- Checks the leader-key lesson: Space is the leader, and Space then n
-- switches relative numbers.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local hints = dofile(os.getenv("MODULE_DIR") .. "/_lib/hints.lua")

local err = nc.start_error()
if err then
  nc.fail(hints.start_message(err))
  return nc.done()
end

local leader = vim.g.mapleader
if leader == "<Space>" or leader == "<space>" then
  nc.fail("the leader is the text <Space>, not the key: write the key itself between the quotes")
elseif leader ~= " " then
  nc.fail("Space isn't the leader yet: set vim.g.mapleader to the key itself, in quotes")
end

nc.scratch({ "one", "two", "three" })
local before = vim.o.relativenumber
pcall(nc.press, "<Space>n")
if vim.o.relativenumber == before then
  if vim.fn.maparg("\\n", "n") ~= "" and leader == " " then
    nc.fail("your <leader>n mapping was made before the leader was set, so it uses \\ instead: set vim.g.mapleader above the mappings")
  elseif leader == " " then
    nc.fail("pressing Space then n doesn't switch relative numbers yet: map <leader>n in Normal mode")
  else
    nc.fail("pressing Space then n doesn't switch relative numbers yet")
  end
end
nc.done()
