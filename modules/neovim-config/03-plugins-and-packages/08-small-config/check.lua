-- Checks one goal of the small-config project, named by $GOAL.
local G = dofile(os.getenv("MODULE_DIR") .. "/_lib/goals.lua")
local nc, cfg = G.nc, G.cfg
local goal = os.getenv("GOAL")

if goal == "start" then
  cfg.stopped(nc, {
    { "module 'greet'", "greet waits in opt/: load it with packadd above the line that calls setup" },
    { "module '", "give require the name alone: no lua/ in front and no .lua at the end" },
  })
  return nc.done()
end
if nc.start_error() then
  nc.fail("fix the start-up error first: see starts without errors")
  return nc.done()
end

local EARLIER = "earlier keys still work"
local greet = package.loaded.greet

-- The six settings from Your config file, as Neovim's defaults set them back.
local DEFAULTS = { number = false, relativenumber = false, expandtab = false, tabstop = 8, shiftwidth = 8, signcolumn = "auto" }
local ORDER = { "number", "relativenumber", "expandtab", "tabstop", "shiftwidth", "signcolumn" }
local function right(name)
  local v = vim.o[name]
  if name == "signcolumn" then
    return v == "yes" or v:match("^yes:%d$") ~= nil
  elseif name == "tabstop" or name == "shiftwidth" then
    return v == 4
  end
  return v == true
end

if goal == "settings" then
  if package.loaded.settings == nil then
    nc.fail("init.lua doesn't load lua/settings.lua with require yet")
    return nc.done()
  end
  -- Set the options back, then run settings.lua again on its own (finding I1).
  for name, v in pairs(DEFAULTS) do
    vim.o[name] = v
  end
  package.loaded.settings = nil
  local ok, err = pcall(require, "settings")
  if not ok then
    nc.fail("lua/settings.lua stopped with an error: " .. tostring(err):match("[^\n]*"))
    return nc.done()
  end
  local missing = {}
  for _, name in ipairs(ORDER) do
    if not right(name) then
      missing[#missing + 1] = name
    end
  end
  if #missing == #ORDER then
    nc.fail("lua/settings.lua doesn't set any of the settings yet: move them from init.lua into it")
  elseif #missing > 0 then
    nc.fail("lua/settings.lua doesn't set these the way Your config file did yet: " .. table.concat(missing, ", "))
  end
elseif goal == "packadd" then
  if vim.g.loaded_greet ~= true then
    nc.fail("greet isn't loaded: it waits in opt/, so load it with packadd")
  end
elseif goal == "setup" then
  if vim.g.loaded_greet ~= true then
    nc.fail("greet isn't loaded yet: see greet loaded with packadd")
  elseif not greet or not greet.did_setup then
    nc.fail("greet's setup hasn't run yet: call it, with brackets holding a table of choices")
  else
    local c = greet.config
    if c.greeting ~= "Welcome" then
      nc.fail("greeting isn't the text the task gives: check its spelling, capitals and quotes")
    end
    if type(c.name) ~= "string" or vim.trim(c.name) == "" then
      nc.fail("name needs to be your name, as text in quotes")
    elseif c.name == "friend" then
      nc.fail("name is still greet's own default: set it to your name")
    end
  end
elseif goal == "greets" then
  if vim.g.mapleader ~= " " then
    nc.fail("the leader isn't Space any more: see " .. EARLIER)
  elseif not greet or not greet.did_setup then
    nc.fail("greet isn't set up yet: see greet set up")
  elseif cfg.mapped("\\g", "n") then
    nc.fail("<leader>g was mapped before the leader was set, so it uses \\ instead of Space: put the mapping below vim.g.mapleader")
  else
    vim.g.greet_last = nil
    nc.scratch({ "one" })
    nc.press("<Space>g")
    if vim.g.greet_last == nil then
      if cfg.mapped(" g", "n") then
        nc.fail("pressing Space then g doesn't greet: make its action run greet's :Greet command")
      else
        nc.fail("Space then g isn't mapped in Normal mode yet")
      end
    elseif vim.g.greet_last ~= "Welcome, " .. tostring(greet.config.name) .. "!" then
      nc.fail("Space then g greets, but not with your setup's choices: see greet set up")
    end
  end
elseif goal == "earlier" then
  if G.leader() then
    G.leader_saves("w", EARLIER)
    G.leader_toggles(EARLIER)
  end
  G.jk()
  G.trim()
elseif goal == "own-plugin" then
  local work = os.getenv("WORK_DIR")
  local found = vim.fn.globpath(work, "data/nvim/site/pack/mine/start/*/**/*.lua", false, true)
  vim.list_extend(found, vim.fn.globpath(work, "config/nvim/pack/mine/start/*/**/*.lua", false, true))
  if #found == 0 then
    nc.fail("there's no plugin of your own under pack/mine/start yet")
  end
else
  nc.fail("unknown goal " .. tostring(goal))
end
nc.done()
