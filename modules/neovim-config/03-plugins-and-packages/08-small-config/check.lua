-- Checks one goal of the small-config project, named by GOAL.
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

local greet = package.loaded.greet
local loaded = vim.g.loaded_greet == true and vim.o.runtimepath:find("/pack/[^/,]+/opt/greet") ~= nil
local c = greet and greet.config or {}
local named = type(c.name) == "string" and c.name ~= "friend" and vim.trim(c.name) ~= ""
local set_up = greet and greet.did_setup and c.greeting == "Welcome" and named
local leader = cfg.leader_problem({ "w", "n", "g" })

if goal == "start" then
  -- Nothing more: no start-up error is the goal.
elseif goal == "settings" then
  -- Prove the options come from lua/settings.lua: set them back to Neovim's
  -- defaults, forget the module, and run it again on its own.
  local was_loaded = package.loaded.settings ~= nil
  vim.o.number = false
  vim.o.relativenumber = false
  vim.o.expandtab = false
  vim.o.tabstop = 8
  vim.o.shiftwidth = 8
  vim.o.signcolumn = "auto"
  package.loaded.settings = nil
  local ok, why = pcall(require, "settings")
  if not ok then
    if tostring(why):find("module 'settings' not found", 1, true) then
      nc.fail("there's no lua/settings.lua in the config folder: keep the file at config/nvim/lua/settings.lua")
    else
      nc.fail("lua/settings.lua stops with an error when it runs: " .. (tostring(why):match("[^\n]*"):gsub("^%S-([^/%s]+%.lua:%d+:)", "%1")))
    end
  else
    local missing = {}
    if vim.o.number ~= true then table.insert(missing, "number") end
    if vim.o.relativenumber ~= true then table.insert(missing, "relativenumber") end
    if vim.o.tabstop ~= 4 then table.insert(missing, "tabstop") end
    if vim.o.shiftwidth ~= 4 and not (vim.o.shiftwidth == 0 and vim.o.tabstop == 4) then table.insert(missing, "shiftwidth") end
    if vim.o.expandtab ~= true then table.insert(missing, "expandtab") end
    local sc = vim.o.signcolumn
    if not (sc == "yes" or sc:match("^yes:%d$")) then table.insert(missing, "signcolumn") end
    if #missing > 0 then
      nc.fail("lua/settings.lua, run on its own, doesn't set " .. table.concat(missing, ", ") .. " as the task asks: move those lines into it")
    end
    if not was_loaded then
      nc.fail("init.lua doesn't load lua/settings.lua: require it from init.lua")
    end
  end
elseif goal == "packadd" then
  if not loaded then
    nc.fail("greet isn't loaded yet: packadd it in init.lua, above its setup")
  end
elseif goal == "setup" then
  if not loaded then
    nc.fail("greet isn't loaded yet: see greet loaded with packadd")
  elseif not (greet and greet.did_setup) then
    nc.fail("greet isn't set up yet: call its setup function with a table of choices")
  else
    if c.greeting ~= "Welcome" then
      nc.fail("the greeting isn't the one the task gives: check what greeting is set to (all lower case)")
    end
    if not named then
      nc.fail("set name to your own name, as text in quotes")
    end
  end
elseif goal == "greets" then
  if not set_up then
    nc.fail("greet isn't set up as the task asks yet: see greet set up")
  elseif leader then
    nc.fail("the leader isn't Space yet: see earlier keys still work")
  else
    vim.g.greet_last = nil
    cfg.press(nc, "<Space>g")
    if vim.g.greet_last ~= "Welcome, " .. c.name .. "!" then
      nc.fail("Space then g doesn't greet yet: map <leader>g to greet's :Greet command")
    end
  end
elseif goal == "keys" then
  if leader then
    nc.fail(leader)
  else
    if not cfg.saves(nc, "<Space>w") then
      nc.fail("Space then w doesn't save the file any more")
    end
    local before = vim.o.relativenumber
    cfg.press(nc, "<Space>n")
    local once = vim.o.relativenumber
    cfg.press(nc, "<Space>n")
    if once == before or vim.o.relativenumber ~= before then
      nc.fail("Space then n doesn't switch relative numbers any more")
    end
  end
  if cfg.jk_line(nc) ~= "hell" then
    nc.fail("jk doesn't leave Insert mode any more")
  end
  local on_disk = cfg.trims(nc)
  if not on_disk then
    nc.fail("writing a file doesn't trim the spaces at its line ends any more")
  end
elseif goal == "own" then
  if #cfg.scripts_matching("/pack/mine/start/[^/]+/plugin/[^/]+$") == 0 then
    nc.fail("no plugin under pack/mine/start ran at start yet")
  end
else
  nc.fail("unknown goal: " .. tostring(goal))
end
nc.done()
