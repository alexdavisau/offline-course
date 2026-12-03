-- Checks one goal of the apply-settings project, named by $GOAL. Every
-- test runs in a fresh Neovim (nvim --clean -l). Apart from "start", each
-- goal tests settings.apply alone: the options are scrambled after
-- require("settings") and before apply.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")
local goal = os.getenv("GOAL")

local OPTS = { "number", "relativenumber", "tabstop", "shiftwidth", "expandtab", "signcolumn" }
local WANT = {
  number = true, relativenumber = true, tabstop = 4, shiftwidth = 4, expandtab = true, signcolumn = "yes",
}

if goal == "start" then
  local lines, code, out = L.run("main.lua")
  if code ~= 0 then
    return L.fail("main.lua stopped with an error: " .. L.error_line(out))
  end
  if not L.has_line(lines, "settings applied") then
    L.fail("main.lua doesn't print settings applied yet")
  end
  return
end

-- Reports the six options, as JSON, from inside a probe, and sets them to
-- values that are neither Neovim's defaults nor the module's, so a goal
-- only passes when apply itself sets them.
local REPORT = [[
local NAMES = { "number", "relativenumber", "tabstop", "shiftwidth", "expandtab", "signcolumn" }
local function now()
  local o = {}
  for _, name in ipairs(NAMES) do
    o[name] = vim.o[name]
  end
  return o
end
local function scramble()
  vim.o.number, vim.o.relativenumber, vim.o.expandtab = false, false, false
  vim.o.tabstop, vim.o.shiftwidth, vim.o.signcolumn = 3, 3, "no"
end
]]

local function option_problem(o, names)
  for _, name in ipairs(names or OPTS) do
    if o[name] ~= WANT[name] then
      return name
    end
  end
end

-- Loads settings.lua, scrambles the options after require (so options set
-- at the top of the file don't count), then runs the goal's calls to
-- apply. Returns the probe's report, or a failure has been given.
local function probe_apply()
  local probe = REPORT .. "local goal = " .. vim.json.encode(goal) .. "\n" .. [[
local ok, m = pcall(require, "settings")
local r = {}
if not ok then
  r.load_err = tostring(m)
elseif type(m) ~= "table" or type(m.apply) ~= "function" then
  r.missing = true
elseif goal == "apply" then
  scramble()
  local ok2, ret = pcall(m.apply, {})
  r.err = not ok2 and tostring(ret) or nil
  r.o = now()
  r.ret = type(ret) == "table" and ret or type(ret)
  if ok2 then
    local ok3, ret2 = pcall(m.apply, { tabstop = 2 })
    r.err = not ok3 and tostring(ret2) or nil
    r.ret2 = type(ret2) == "table" and ret2 or type(ret2)
  end
elseif goal == "overrides" then
  scramble()
  local ok2, e2 = pcall(m.apply, { tabstop = 2 })
  r.err = not ok2 and tostring(e2) or nil
  r.o = now()
  local ok3, e3 = pcall(m.apply, { wrapp = true })
  r.unknown = ok3 and "no error" or tostring(e3)
else
  scramble()
  local ok2, e2 = pcall(m.apply, {})
  r.err = not ok2 and tostring(e2) or nil
  r.o = now()
  r.width = vim.fn.strdisplaywidth("\t")
  vim.cmd("enew!")
  vim.api.nvim_buf_set_lines(0, 0, -1, false, { "x" })
  vim.api.nvim_feedkeys(">>", "x", false)
  r.indented = vim.api.nvim_buf_get_lines(0, 0, 1, false)[1]
end
io.stdout:write("@@" .. vim.json.encode(r) .. "\n")]]
  local r = L.probe(probe, "", { "settings.lua" })
  if not r then
    L.fail("settings.lua couldn't be loaded: run main.lua to see why")
    return nil
  end
  if r.load_err then
    local why = L.error_line(r.load_err, "settings.lua"):gsub("^error loading module '[^']*' from file '[^']*':%s*", "")
    L.fail("settings.lua couldn't be loaded: " .. why)
    return nil
  end
  if r.missing then
    L.fail("settings.lua has no function M.apply yet")
    return nil
  end
  if r.err then
    L.fail("calling apply stops with an error: " .. L.error_line(r.err, "settings.lua"))
    return nil
  end
  return r
end

if goal == "apply" then
  local r = probe_apply()
  if not r then
    return
  end
  local bad = option_problem(r.o)
  if bad then
    return L.fail("after apply({}), " .. bad .. " isn't the default from M.defaults: set every merged setting with vim.o")
  end
  if type(r.ret) ~= "table" or not vim.deep_equal(r.ret, WANT) then
    return L.fail("apply({}) doesn't return the merged table: hand it back with return")
  end
  if type(r.ret2) ~= "table" or r.ret2.tabstop ~= 2 then
    return L.fail("apply({ tabstop = 2 }) doesn't return a table with tabstop 2: return the merged table, not M.defaults")
  end
  return
end

if goal == "overrides" then
  local r = probe_apply()
  if not r then
    return
  end
  if r.o.tabstop ~= 2 then
    return L.fail("apply({ tabstop = 2 }) doesn't set tabstop to 2: apply the merged table, not M.defaults")
  end
  local bad = option_problem(r.o, { "number", "relativenumber", "shiftwidth", "expandtab", "signcolumn" })
  if bad then
    return L.fail("apply({ tabstop = 2 }) doesn't set " .. bad .. " to its default: set every merged setting with vim.o")
  end
  if r.unknown ~= "unknown setting: wrapp" then
    return L.fail("apply({ wrapp = true }) should stop with unknown setting: wrapp: merge with M.merge")
  end
  return
end

if goal == "numbers" or goal == "tabs" or goal == "signs" then
  local r = probe_apply()
  if not r then
    return
  end
  if goal == "numbers" then
    if not (r.o.number and r.o.relativenumber) then
      L.fail("after apply({}), line numbers and relative numbers aren't both on: set every merged setting with vim.o")
    end
  elseif goal == "tabs" then
    if r.width ~= 4 or r.o.shiftwidth ~= 4 or r.indented ~= "    x" then
      L.fail("after apply({}), a tab isn't 4 columns or >> doesn't indent by 4 spaces: set every merged setting with vim.o")
    end
  elseif r.o.signcolumn ~= "yes" then
    L.fail("after apply({}), the sign column isn't always shown: set every merged setting with vim.o")
  end
  return
end

L.fail("unknown goal " .. tostring(goal))
