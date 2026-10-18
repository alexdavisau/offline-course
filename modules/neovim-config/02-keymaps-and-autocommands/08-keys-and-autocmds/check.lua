-- Checks one goal of the keys-and-autocmds project, named by GOAL.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")
local goal = os.getenv("GOAL")

local err = nc.start_error()
if err then
  if goal == "start" then
    nc.fail(cfg.start_message(err))
  else
    nc.fail("fix the start-up error first: see starts without errors")
  end
  return nc.done()
end

local leader = cfg.leader_problem({ "w", "n" })

if goal == "start" then
  -- Nothing more: no start-up error is the goal.
elseif goal == "settings" then
  for _, p in ipairs(cfg.settings_problems(nc)) do
    nc.fail(p)
  end
elseif goal == "leader" then
  if leader then
    nc.fail(leader)
  end
elseif goal == "save" then
  if not cfg.saves(nc, "<Space>w") then
    if leader then
      nc.fail("the leader isn't Space yet: see Space is the leader")
    else
      nc.fail("Space then w doesn't save the file yet: map <leader>w to the save command, ending with <cr>")
    end
  end
elseif goal == "toggle" then
  local before = vim.o.relativenumber
  cfg.press(nc, "<Space>n")
  local once = vim.o.relativenumber
  cfg.press(nc, "<Space>n")
  if once == before or vim.o.relativenumber ~= before then
    if leader then
      nc.fail("the leader isn't Space yet: see Space is the leader")
    else
      nc.fail("Space then n doesn't switch relative numbers on and off yet: map <leader>n to the command in the task")
    end
  end
elseif goal == "jk" then
  local line = cfg.jk_line(nc)
  if line ~= "hell" then
    if vim.fn.maparg("jk", "i") ~= "" then
      nc.fail("jk is mapped in Insert mode, but typing it doesn't leave Insert mode: the action should be the Escape key, in angle brackets")
    elseif vim.fn.maparg("jk", "n") ~= "" then
      nc.fail("jk is mapped, but not in Insert mode: the first input picks the mode")
    else
      nc.fail("typing jk in Insert mode still just types the letters: map jk in Insert mode")
    end
  end
elseif goal == "trim" then
  local on_disk, in_buf = cfg.trims(nc)
  if not on_disk then
    if in_buf then
      nc.fail("the spaces are trimmed after the file is written, so the file on disk keeps them: pick the event that happens just before a write")
    else
      nc.fail("writing a file doesn't trim its spaces yet: make an autocommand that runs trim_spaces")
    end
  end
else
  nc.fail("unknown goal: " .. tostring(goal))
end
nc.done()
