-- Checks the counting-loops lesson: the tab stop columns 1, 1 + tabstop, ...
-- up to columns, one per line, from the two variables.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local text = L.read("main.lua") or ""
local cases = {
  { nil, nil, { "1", "5", "9", "13", "17" } },
  { "8", "30", { "1", "9", "17", "25" } },
  { "3", "10", { "1", "4", "7", "10" } },
}
for i, case in ipairs(cases) do
  local body = text
  if case[1] then
    body = L.set_local(text, "tabstop", case[1])
    body = body and L.set_local(body, "columns", case[2])
    if not body then
      return L.fail("keep the lines local tabstop = 4 and local columns = 18 at the top of main.lua")
    end
  end
  local _, lines, code, out = L.probe(body, "")
  if code ~= 0 then
    return L.fail("main.lua stopped with an error: " .. L.error_line(out, "main.lua"))
  end
  if i == 1 and #lines == 0 then
    return L.fail("main.lua doesn't print anything yet: count with a for loop")
  end
  if not L.same_lines(lines, case[3]) then
    if i == 1 then
      return L.fail("main.lua should print 5 columns, one per line, smallest first: check the start, the end and the step")
    end
    return L.fail("with other values the columns are wrong: work them out from tabstop and columns, and include a tab stop at columns itself")
  end
end
