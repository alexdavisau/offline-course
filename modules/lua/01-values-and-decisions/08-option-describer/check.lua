-- Checks one goal of the option-describer project, named by $GOAL. Each goal
-- runs main.lua as it is and with two other sets of values.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")
local goal = os.getenv("GOAL")

-- Each set: the values for the four locals, and the line each goal expects.
local sets = {
  { values = nil, numbers = "line numbers on", tabs = "a tab is 4 columns",
    signs = "sign column: always", colours = "no colour column" },
  { values = { number = "false", tabstop = "8", signcolumn = '"no"', colorcolumn = '"100"' },
    numbers = "line numbers off", tabs = "a tab is 8 columns",
    signs = "sign column: never", colours = "colour column at 100" },
  { values = { number = "true", tabstop = "2", signcolumn = '"auto"', colorcolumn = '"80"' },
    numbers = "line numbers on", tabs = "a tab is 2 columns",
    signs = "sign column: when needed", colours = "colour column at 80" },
}
local others = {
  numbers = { "line numbers on", "line numbers off" },
  signs = { "sign column: always", "sign column: never", "sign column: when needed" },
}
local names = { "number", "tabstop", "signcolumn", "colorcolumn" }
-- How each goal's sentence starts, to tell a wrong sentence from none.
local starts = { numbers = "^line numbers ", tabs = "^a tab is ", signs = "^sign column",
  colours = "colour column" }

local text = L.read("main.lua") or ""
local runs = {}
for i, set in ipairs(sets) do
  local path = "main.lua"
  if set.values then
    local changed = text
    for _, name in ipairs(names) do
      changed = changed and L.set_local(changed, name, set.values[name])
    end
    if not changed then
      if goal == "start" then
        L.fail("keep the four local lines at the top of main.lua, one per setting, such as local colorcolumn = nil")
      else
        L.fail("fix the first goal first: see runs without errors")
      end
      return
    end
    path = (L.copy(changed))
  end
  local lines, code, out = L.run(path)
  runs[i] = { lines = lines, code = code, out = out }
end

if goal == "start" then
  for i, r in ipairs(runs) do
    if r.code ~= 0 then
      local which = i == 1 and "as it is" or "with other values"
      return L.fail("main.lua " .. which .. " stopped with an error: " .. L.error_line(r.out, "main.lua"))
    end
  end
  return
end
for _, r in ipairs(runs) do
  if r.code ~= 0 then
    return L.fail("fix the error first: see runs without errors")
  end
end

if not sets[1][goal] then
  return L.fail("unknown goal " .. tostring(goal))
end
for i, set in ipairs(sets) do
  local lines = runs[i].lines
  local want = set[goal]
  if not L.has_line(lines, want) then
    if i == 1 then
      for _, line in ipairs(lines) do
        if line:find(starts[goal]) then
          return L.fail("for the starter values, main.lua prints the wrong sentence: check the test and the words")
        end
      end
      return L.fail("for the starter values, main.lua doesn't print the sentence yet: check the words and spaces")
    end
    return L.fail("the sentence doesn't change with the values: work it out from the variable, don't type it in")
  end
  -- Only one sentence of the kind: an if that prints both fails.
  for _, other in ipairs(others[goal] or {}) do
    if other ~= want and L.has_line(lines, other) then
      return L.fail("main.lua prints more than one of these sentences: only one should print")
    end
  end
  if goal == "colours" then
    local count = 0
    for _, line in ipairs(lines) do
      if line == "no colour column" or line:find("^colour column at ") then
        count = count + 1
      end
    end
    if count > 1 then
      return L.fail("main.lua prints more than one colour column sentence: only one should print")
    end
  end
end
