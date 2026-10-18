-- Checks one goal of the small-config project, named by GOAL.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local hints = dofile(os.getenv("MODULE_DIR") .. "/_lib/hints.lua")
local goals = dofile(os.getenv("MODULE_DIR") .. "/_lib/goals.lua")
local gc = dofile(os.getenv("MODULE_DIR") .. "/_lib/greetcheck.lua")
local goal = os.getenv("GOAL")
local work = os.getenv("WORK_DIR")

local err = nc.start_error()
if err then
  if goal == "starts" then
    nc.fail(hints.start_message(err))
  else
    nc.fail("Neovim stopped reading your config at start-up: fix that first (see the goal \"starts without errors\")")
  end
  return nc.done()
end

local function settings()
  if package.loaded.settings == nil then
    if vim.fn.filereadable(work .. "/config/nvim/lua/settings.lua") == 0 then
      return { "there's no config/nvim/lua/settings.lua yet: make it with :e and save it with :w ++p" }
    end
    return { "lua/settings.lua isn't loaded: require it from init.lua, by its name alone" }
  end
  return goals.chapter1(nc)
end

local function packadd()
  if vim.g.loaded_greet ~= true then
    return { "greet isn't loaded at start: it's in opt/, so load it with packadd in init.lua" }
  end
  return {}
end

local function set_up()
  if vim.g.loaded_greet ~= true then
    return { "greet isn't loaded yet, so it can't be set up: see the goal \"greet loaded with packadd\"" }
  end
  return gc.set_up("Welcome")
end

local function leader_g()
  if vim.g.loaded_greet ~= true then
    return { "greet isn't loaded yet: see the goal \"greet loaded with packadd\"" }
  end
  local greet = require("greet")
  vim.g.greet_last = nil
  nc.scratch({ "" })
  pcall(nc.press, "<Space>g")
  if vim.g.greet_last == nil then
    if vim.fn.maparg("\\g", "n") ~= "" then
      return { "your <leader>g mapping was made before the leader was set, so it uses \\ instead: put it below the leader line" }
    end
    return { "pressing Space then g doesn't say hello yet: map <leader>g in Normal mode" }
  end
  if vim.g.greet_last ~= greet.message() or greet.config.greeting ~= "Welcome" then
    return { "Space then g greets, but not with the greeting the task asks for: check greet's setup" }
  end
  return {}
end

local function earlier()
  local f = {}
  for _, test in ipairs({ goals.leader, goals.leader_saves, goals.leader_relnum, goals.jk, goals.trim }) do
    vim.list_extend(f, test(nc))
  end
  return f
end

-- Stretch: a plugin of the learner's own under pack/mine/start, on the runtime path.
local function own_plugin()
  local dirs = {}
  for _, base in ipairs({ "/data/nvim/site/pack/mine/start/*", "/config/nvim/pack/mine/start/*" }) do
    vim.list_extend(dirs, vim.fn.glob(work .. base, false, true))
  end
  for _, dir in ipairs(dirs) do
    local files = vim.fn.globpath(dir, "{plugin,lua}/**/*.lua", false, true)
    if #files > 0 then
      for _, p in ipairs(vim.api.nvim_list_runtime_paths()) do
        if vim.fs.normalize(p) == vim.fs.normalize(dir) then
          return {}
        end
      end
    end
  end
  return { "no plugin of your own yet: make one under pack/mine/start/<name>/, as in Plugins that load at start" }
end

local run = {
  starts = function() return {} end,
  settings = settings,
  packadd = packadd,
  setup = set_up,
  greets = leader_g,
  earlier = earlier,
  own = own_plugin,
}
if run[goal] then
  for _, msg in ipairs(run[goal]()) do
    nc.fail(msg)
  end
else
  nc.fail("unknown goal " .. tostring(goal))
end
nc.done()
