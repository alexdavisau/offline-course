-- Checks one goal of the settings-table project, named by $GOAL. Each goal
-- runs main.lua as it is and with two settings added to the table.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")
local goal = os.getenv("GOAL")

local base = {
  "expandtab = true", "number = true", "relativenumber = true",
  "shiftwidth = 4", "signcolumn = yes", "tabstop = 4",
}
local more = vim.list_extend(vim.deepcopy(base), { "wrap = false", "colorcolumn = 80" })
table.sort(more)

local text = L.read("main.lua") or ""
local changed, n = text:gsub("(local%s+settings%s*=%s*{)", '%1\n  wrap = false,\n  colorcolumn = "80",', 1)
if n == 0 then
  if goal == "start" then
    L.fail("keep the table in a local called settings at the top of main.lua")
  else
    L.fail("fix the first goal first: see runs without errors")
  end
  return
end

local runs = {}
for i, body in ipairs({ text, changed }) do
  local _, lines, code, out = L.probe(body, "")
  runs[i] = { lines = lines, code = code, out = out, want = i == 1 and base or more }
end

if goal == "start" then
  for i, r in ipairs(runs) do
    if r.code ~= 0 then
      local msg = L.error_line(r.out, "main.lua")
      if msg:find("concatenate", 1, true) and msg:find("boolean", 1, true) then
        msg = msg .. " (true and false need tostring before they can join)"
      end
      return L.fail("main.lua" .. (i == 1 and "" or " with more settings") .. " stopped with an error: " .. msg)
    end
  end
  return
end
for _, r in ipairs(runs) do
  if r.code ~= 0 then
    return L.fail("fix the error first: see runs without errors")
  end
end

-- The lines that look like a setting, in the order printed.
local function setting_lines(lines)
  local out = {}
  for _, line in ipairs(lines) do
    if line:find("^[%w_]+ = ") then
      out[#out + 1] = line
    end
  end
  return out
end

for i, r in ipairs(runs) do
  local got = setting_lines(r.lines)
  local which = i == 1 and "" or " (in the copy with more settings)"
  if goal == "lines" then
    local seen, wanted = {}, {}
    for _, w in ipairs(r.want) do
      wanted[w] = true
    end
    for _, line in ipairs(got) do
      if seen[line] then
        return L.fail("a setting is printed more than once" .. which)
      end
      if not wanted[line] then
        return L.fail("a line isn't one of the settings in the form name = value" .. which .. ": check the spaces and the value")
      end
      seen[line] = true
    end
    if #got ~= #r.want then
      if i == 2 then
        return L.fail("the copy with more settings doesn't print all of them: loop over the table, don't type the names in")
      end
      return L.fail("not every setting is printed yet: there should be one line for each of the " .. #r.want)
    end
  elseif goal == "sorted" then
    if #got ~= #r.want then
      return L.fail("print every setting first: see one line per setting")
    end
    local sorted = vim.deepcopy(got)
    table.sort(sorted)
    if not L.same_lines(got, sorted) then
      return L.fail("the settings aren't in sorted order yet" .. which .. ": sort the names, then loop over them with ipairs")
    end
  elseif goal == "count" then
    local want = #r.want .. " settings"
    local counts = 0
    for _, line in ipairs(r.lines) do
      if line:find("^%d+ settings$") then
        counts = counts + 1
      end
    end
    if counts > 1 then
      return L.fail("the count is printed more than once: print it once, after the loop")
    end
    if r.lines[#r.lines] == "0 settings" then
      return L.fail("the count is 0: # gives 0 for a map, so count the list of names")
    end
    if r.lines[#r.lines] ~= want then
      if i == 2 and L.has_line(runs[1].lines, "6 settings") then
        return L.fail("the count doesn't change when settings are added: count them with #, don't type it in")
      end
      return L.fail("the last line isn't the count yet, in the form 6 settings")
    end
  else
    return L.fail("unknown goal " .. tostring(goal))
  end
end
