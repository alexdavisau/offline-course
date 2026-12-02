-- Checks one goal of the settings-module project, named by $GOAL.
-- settings.lua is loaded with require in a copy, and merge called directly.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")
local goal = os.getenv("GOAL")

local DEFAULTS = {
  number = "boolean true", relativenumber = "boolean true", expandtab = "boolean true",
  tabstop = "number 4", shiftwidth = "number 4", signcolumn = "string yes",
}

-- Runs in a copy of the working copy: loads settings fresh for each test
-- and reports every value as "type value", so true and "true" differ.
local PROBE = [[
local function enc(t)
  if type(t) ~= "table" then
    return type(t)
  end
  local out = {}
  for k, v in pairs(t) do
    out[tostring(k)] = type(v) .. " " .. tostring(v)
  end
  return out
end
local function fresh()
  package.loaded.settings = nil
  local ok, m = pcall(require, "settings")
  return ok, m
end
local r = {}
local ok, m = fresh()
if not ok then
  r.load = tostring(m)
elseif type(m) ~= "table" then
  r.load = "no table"
else
  r.defaults = enc(m.defaults)
  r.has_merge = type(m.merge) == "function"
  if r.has_merge then
    local ok1, b = pcall(m.merge, {})
    r.empty = ok1 and enc(b) or ("error: " .. tostring(b))
    ok, m = fresh()
    local ok2, a = pcall(m.merge, { tabstop = 8 })
    r.eight = ok2 and enc(a) or ("error: " .. tostring(a))
    r.same = ok2 and a == m.defaults
    r.after = enc(m.defaults)
    ok, m = fresh()
    local ok3, e = pcall(m.merge, { wrapp = true })
    r.unknown = ok3 and "no error" or tostring(e)
  end
end
io.stdout:write("@@" .. vim.json.encode(r) .. "\n")]]

local function same(a, b)
  return type(a) == "table" and vim.deep_equal(a, b)
end

local lines, code, out = L.run("main.lua")
if goal == "start" then
  if code ~= 0 then
    L.fail("main.lua stopped with an error: " .. L.error_line(out))
  end
  return
end

local r = L.probe(PROBE, "", { "settings.lua" })
if not r then
  return L.fail("settings.lua couldn't be loaded: run main.lua to see why")
end
if r.load then
  if r.load == "no table" then
    return L.fail("settings.lua doesn't return its table: keep return M as its last line")
  end
  return L.fail("require(\"settings\") stops with an error: " .. L.error_line(r.load, "settings.lua"))
end

local eight = vim.deepcopy(DEFAULTS)
eight.tabstop = "number 8"

if goal == "defaults" then
  if type(r.defaults) ~= "table" then
    return L.fail("settings.lua has no M.defaults table yet")
  end
  for name, want in pairs(DEFAULTS) do
    local have = r.defaults[name]
    if have == nil then
      return L.fail("M.defaults has no " .. name .. " yet")
    end
    if have ~= want then
      local kind = want:match("^%a+")
      if have:match("^%a+") ~= kind then
        return L.fail("M.defaults." .. name .. " should be a " .. kind .. ": check the quotes")
      end
      return L.fail("M.defaults." .. name .. " isn't the value the settings table has")
    end
  end
  for name in pairs(r.defaults) do
    if not DEFAULTS[name] then
      return L.fail("M.defaults has a setting that isn't one of the six: " .. name)
    end
  end
elseif goal == "merge" then
  if not same(r.defaults, DEFAULTS) then
    return L.fail("fix M.defaults first: see defaults are the six settings")
  end
  if not r.has_merge then
    return L.fail("settings.lua has no function M.merge yet")
  end
  if type(r.eight) == "string" and r.eight:find("^error: ") then
    return L.fail("merge({ tabstop = 8 }) stops with an error: " .. L.error_line(r.eight:gsub("^error: ", ""), "settings.lua"))
  end
  if type(r.eight) ~= "table" then
    return L.fail("merge({ tabstop = 8 }) doesn't return a table: hand the new table back with return")
  end
  if r.eight.tabstop ~= "number 8" then
    return L.fail("merge({ tabstop = 8 }) doesn't give tabstop 8: store each override in the new table")
  end
  if not same(r.eight, eight) then
    return L.fail("merge({ tabstop = 8 }) doesn't keep every other default: copy all of them first")
  end
  if not same(r.empty, DEFAULTS) then
    return L.fail("merge({}) doesn't give the defaults")
  end
elseif goal == "unchanged" then
  if not r.has_merge or not same(r.eight, eight) then
    return L.fail("fix merge first: see overrides win")
  end
  if r.same then
    return L.fail("merge returns M.defaults itself: build a new table, as the Example's copy does")
  end
  if not same(r.after, DEFAULTS) then
    return L.fail("merge changes M.defaults: store the overrides in the new table, not in M.defaults")
  end
elseif goal == "unknown" then
  if not r.has_merge then
    return L.fail("settings.lua has no function M.merge yet")
  end
  if r.unknown == "no error" then
    return L.fail("merge({ wrapp = true }) doesn't stop: check each name is in M.defaults first")
  end
  if r.unknown ~= "unknown setting: wrapp" then
    return L.fail("merge({ wrapp = true }) stops, but its message isn't unknown setting: wrapp (use error with 0 as its second value)")
  end
elseif goal == "main" then
  if code ~= 0 then
    return L.fail("fix the error first: see runs without errors")
  end
  -- Loading settings.lua on its own must print nothing: the lines come
  -- from main.lua calling merge, not from settings.lua.
  local _, alone = L.probe('require("settings")', "", { "settings.lua" })
  if #alone > 0 then
    return L.fail("settings.lua prints when it's loaded: leave printing to main.lua, and only define things in the module")
  end
  local want = {
    "expandtab = true", "number = true", "relativenumber = true", "shiftwidth = 2",
    "signcolumn = yes", "tabstop = 2", "unknown setting: tabstp",
  }
  if not L.same_lines(lines, want) then
    return L.fail("Run doesn't show the merged settings and the message yet: see the other goals")
  end
else
  L.fail("unknown goal " .. tostring(goal))
end
