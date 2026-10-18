-- Checks the leader-key lesson: Space is the leader, and Space then n
-- switches relativenumber.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")

if cfg.stop_on_start_error(nc) then
  return
end
local problem = cfg.leader_problem({ "n" })
if problem then
  nc.fail(problem)
  return nc.done()
end
local before = vim.o.relativenumber
cfg.press(nc, "<Space>n")
local once = vim.o.relativenumber
cfg.press(nc, "<Space>n")
if once == before or vim.o.relativenumber ~= before then
  nc.fail("Space then n doesn't switch relative numbers on and off yet: map <leader>n to the command in the task")
end
nc.done()
