-- Checks one goal of the apply-settings project, named by $GOAL. Every
-- test runs in a fresh Neovim (nvim --clean -l), so options start at
-- Neovim's defaults.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")
local goal = os.getenv("GOAL")

local OPTS = { "number", "relativenumber", "tabstop", "shiftwidth", "expandtab", "signcolumn" }
local WANT = {
  number = true, relativenumber = true, tabstop = 4, shiftwidth = 4, expandtab = true, signcolumn = "yes",
}

local main = L.read("main.lua") or ""
local settings = L.read("settings.lua") or ""
local lines, code, out = L.run("main.lua")

if goal == "start" then
  if code ~= 0 then
    return L.fail("main.lua stopped with an error: " .. L.error_line(out))
  end
  if not L.has_line(lines, "settings applied") then
    L.fail("main.lua doesn't print settings applied yet")
  end
  return
end

-- Reports the six options, as JSON, from inside a probe.
local REPORT = [[
local function now()
  local o = {}
  for _, name in ipairs({ "number", "relativenumber", "tabstop", "shiftwidth", "expandtab", "signcolumn" }) do
    o[name] = vim.o[name]
  end
  return o
end
]]

local function option_problem(o, names)
  for _, name in ipairs(names or OPTS) do
    if o[name] ~= WANT[name] then
      return name
    end
  end
end

if goal == "apply" or goal == "overrides" then
  local probe = REPORT .. "local goal = " .. vim.json.encode(goal) .. "\n" .. [[
local ok, m = pcall(require, "settings")
local r = {}
if not ok then
  r.err = tostring(m)
elseif type(m) ~= "table" or type(m.apply) ~= "function" then
  r.missing = true
elseif goal == "apply" then
  local ok2, ret = pcall(m.apply, {})
  r.err = not ok2 and tostring(ret) or nil
  r.o = now()
  r.ret = type(ret) == "table" and ret or type(ret)
else
  local ok2, e2 = pcall(m.apply, { tabstop = 2 })
  r.err = not ok2 and tostring(e2) or nil
  r.o = now()
  local ok3, e3 = pcall(m.apply, { wrapp = true })
  r.unknown = ok3 and "no error" or tostring(e3)
end
io.stdout:write("@@" .. vim.json.encode(r) .. "\n")]]
  local r = L.probe(probe, "", { "settings.lua" })
  if not r then
    return L.fail("settings.lua couldn't be loaded: run main.lua to see why")
  end
  if r.missing then
    return L.fail("settings.lua has no function M.apply yet")
  end
  if r.err then
    return L.fail("calling apply stops with an error: " .. L.error_line(r.err, "settings.lua"))
  end
  if goal == "apply" then
    local bad = option_problem(r.o)
    if bad then
      return L.fail("after apply({}), " .. bad .. " isn't the default from M.defaults: set every merged setting with vim.o")
    end
    if type(r.ret) ~= "table" or not vim.deep_equal(r.ret, WANT) then
      return L.fail("apply({}) doesn't return the merged table: hand it back with return")
    end
  else
    if r.o.tabstop ~= 2 then
      return L.fail("apply({ tabstop = 2 }) doesn't set tabstop to 2: apply the merged table, not M.defaults")
    end
    local bad = option_problem(r.o, { "number", "relativenumber", "shiftwidth", "expandtab", "signcolumn" })
    if bad then
      return L.fail("apply({ tabstop = 2 }) doesn't set " .. bad .. " to its default")
    end
    if r.unknown ~= "unknown setting: wrapp" then
      return L.fail("apply({ wrapp = true }) should stop with unknown setting: wrapp: merge with M.merge")
    end
  end
  return
end

if goal == "numbers" or goal == "tabs" or goal == "signs" then
  if code ~= 0 then
    return L.fail("fix the error first: see runs without errors")
  end
  local report = REPORT .. [[
local r = { o = now(), width = vim.fn.strdisplaywidth("\t") }
vim.cmd("enew!")
vim.api.nvim_buf_set_lines(0, 0, -1, false, { "x" })
vim.api.nvim_feedkeys(">>", "x", false)
r.indented = vim.api.nvim_buf_get_lines(0, 0, 1, false)[1]
io.stdout:write("@@" .. vim.json.encode(r) .. "\n")]]
  -- settings.lua is wrapped so the probe can see whether main.lua set the
  -- options through settings.apply, not on its own.
  report = report:gsub("local r = { o = now%(%)", "local r = { through = _G.applied_by_settings == true, o = now()")
  local path, dir = L.copy(main .. "\n" .. report .. "\n", {}, "main.lua")
  vim.fn.writefile(vim.split(settings, "\n", { plain = true }), dir .. "/settings_real.lua")
  vim.fn.writefile({
    'local M = require("settings_real")',
    "local real = M.apply",
    "if real then",
    "  M.apply = function(...)",
    "    _G.applied_by_settings = true",
    "    return real(...)",
    "  end",
    "end",
    "return M",
  }, dir .. "/settings.lua")
  local _, _, _, stdout = L.run(path, dir)
  local found = stdout:match("@@([^\n]*)")
  local r = found and vim.json.decode(found)
  if not r then
    return L.fail("main.lua didn't run to the end")
  end
  if not r.through then
    return L.fail("main.lua doesn't call settings.apply: set the options through the module")
  end
  if goal == "numbers" then
    if not (r.o.number and r.o.relativenumber) then
      L.fail("after main.lua runs, line numbers and relative numbers aren't both on: does main.lua call apply?")
    end
  elseif goal == "tabs" then
    if r.width ~= 4 or r.o.shiftwidth ~= 4 or r.indented ~= "    x" then
      L.fail("after main.lua runs, a tab isn't 4 columns or >> doesn't indent by 4 spaces: does main.lua call apply?")
    end
  elseif r.o.signcolumn ~= "yes" then
    L.fail("after main.lua runs, the sign column isn't always shown: does main.lua call apply?")
  end
  return
end

L.fail("unknown goal " .. tostring(goal))
