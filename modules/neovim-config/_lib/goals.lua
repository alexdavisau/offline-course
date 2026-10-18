-- goals: the checks behind this module's project goals, shared by the three
-- projects so that a goal reads the same in each one. Every function reports
-- its problems with nc.fail and returns nothing.
-- Load it with dofile(os.getenv("MODULE_DIR") .. "/_lib/goals.lua").
local G = {}
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")
G.nc, G.cfg = nc, cfg

-- line numbers and relative numbers both on.
function G.numbers()
  if vim.o.number ~= true then
    nc.fail("line numbers are still off: set number to true, without quotes")
  end
  if vim.o.relativenumber ~= true then
    nc.fail("relative numbers are still off: set relativenumber to true, without quotes")
  end
end

-- tabs 4 columns wide, and >> indents by 4 spaces.
function G.tabs()
  if vim.fn.strdisplaywidth("\t") ~= 4 then
    nc.fail("a tab doesn't show at the width the task gives: set tabstop, a number without quotes")
  end
  local line = cfg.lines_after(nc, { "x" }, ">>")[1] or ""
  vim.cmd("silent! bwipeout!")
  local indent = line:match("^%s*")
  if indent:find("\t", 1, true) then
    nc.fail("indents are still made of tab characters: turn on expandtab, so they're spaces")
  elseif #indent ~= 4 then
    nc.fail("one indent isn't the width the task gives: set shiftwidth, a number without quotes")
  end
end

-- the sign column always shown: signcolumn is yes or yes:<n> (F13).
function G.signs()
  local sc = vim.o.signcolumn
  if sc == "yes" or sc:match("^yes:%d$") then
    return
  end
  local code = cfg.init_code() .. "\n" .. cfg.read("config/nvim/lua/settings.lua")
  if sc == "auto" and code:find("signcolumn", 1, true) then
    nc.fail("signcolumn is still auto: text needs quotes")
  elseif sc == "auto" then
    nc.fail("the sign column still shows only when it's needed: set the signcolumn option")
  else
    nc.fail("signcolumn isn't the value the task gives")
  end
end

-- Space is the leader (F14, F24).
function G.leader()
  local leader = vim.g.mapleader
  if leader == " " then
    return true
  end
  if leader == "<Space>" or leader == "<space>" then
    nc.fail("the leader is the text <Space>, not a space: put one space between the quotes")
  elseif leader == nil then
    nc.fail("the leader isn't set yet: set vim.g.mapleader")
  else
    nc.fail("the leader isn't Space yet: put one space between the quotes")
  end
  return false
end

-- A mapping made before the leader was set uses \ (F14).
local function made_too_early(keys)
  return vim.g.mapleader == " " and cfg.mapped("\\" .. keys, "n")
end

-- <leader><keys> saves the file. leader_goal names the goal to point at
-- when the leader is wrong.
function G.leader_saves(keys, leader_goal)
  if vim.g.mapleader ~= " " then
    nc.fail("the leader isn't Space yet: see " .. leader_goal)
    return
  end
  if made_too_early(keys) then
    nc.fail("<leader>" .. keys .. " was mapped before the leader was set, so it uses \\ instead of Space: set vim.g.mapleader above the mappings")
    return
  end
  if not cfg.keys_save(nc, "<Space>" .. keys) then
    if cfg.mapped(" " .. keys, "n") then
      nc.fail("pressing Space then " .. keys .. " doesn't save the file: check the action, and end a :command with <cr>")
    else
      nc.fail("Space then " .. keys .. " isn't mapped in Normal mode yet")
    end
  end
end

-- <leader>n turns relative numbers on and off.
function G.leader_toggles(leader_goal)
  if vim.g.mapleader ~= " " then
    nc.fail("the leader isn't Space yet: see " .. leader_goal)
    return
  end
  if made_too_early("n") then
    nc.fail("<leader>n was mapped before the leader was set, so it uses \\ instead of Space: set vim.g.mapleader above the mappings")
    return
  end
  nc.scratch({ "one" })
  local before = vim.wo.relativenumber
  nc.press("<Space>n")
  local after = vim.wo.relativenumber
  nc.press("<Space>n")
  local back = vim.wo.relativenumber
  vim.cmd("silent! bwipeout!")
  if before == after or after == back then
    if cfg.mapped(" n", "n") then
      nc.fail("pressing Space then n doesn't switch relative numbers: use the action the task gives")
    else
      nc.fail("Space then n isn't mapped in Normal mode yet")
    end
  end
end

-- jk leaves Insert mode, tested by its effect (F15b).
function G.jk()
  local line = cfg.jk_line(nc)
  if line == "hell" then
    return
  end
  if cfg.mapped("jk", "n") and not cfg.mapped("jk", "i") then
    nc.fail("jk is mapped in Normal mode: map it in Insert mode, \"i\"")
  elseif line == "helloEscx" or line == "helloescx" then
    nc.fail("jk types the letters Esc: write the Escape key with angle brackets, as a key name")
  elseif line == "hellojkx" then
    nc.fail("typing jk in Insert mode just types j and k: map jk in Insert mode")
  else
    nc.fail("jk in Insert mode doesn't leave Insert mode: its action should be the Escape key")
  end
end

-- Spaces at line ends are gone from the file on disk after :write.
function G.trim()
  local ok, disk, buf = cfg.trim_result()
  if not ok then
    nc.fail("writing a file gave an error: check your autocommand")
  elseif disk[1] == "tea" and disk[2] == "ok" then
    return
  elseif buf[1] == "tea" and buf[2] == "ok" then
    nc.fail("the spaces go after the file is written, so the file on disk keeps them: use the event just before a write")
  else
    nc.fail("after :write, the file on disk still has spaces at the ends of its lines: run trim_spaces before every write")
  end
end

return G
