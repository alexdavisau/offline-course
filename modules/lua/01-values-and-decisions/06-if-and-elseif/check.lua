-- Checks the if-and-elseif lesson: one line, always, never or when needed,
-- chosen from signcolumn's value.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local text = L.read("main.lua") or ""
local cases = {
  { '"yes"', "always" },
  { '"no"', "never" },
  { '"auto"', "when needed" },
  { '"number"', "when needed" },
}
for i, case in ipairs(cases) do
  local path = "main.lua"
  if i > 1 then
    local changed = L.set_local(text, "signcolumn", case[1])
    if not changed then
      return L.fail('keep the line local signcolumn = "yes" at the top of main.lua')
    end
    path = (L.copy(changed))
  end
  local lines, code, out = L.run(path)
  if code ~= 0 then
    return L.fail("main.lua stopped with an error: " .. L.error_line(out, "main.lua"))
  end
  if #lines == 0 then
    return L.fail("main.lua doesn't print anything for " .. case[1] .. " yet")
  end
  if #lines > 1 then
    return L.fail("main.lua prints more than one line for " .. case[1] .. ": only the first true test should print")
  end
  if lines[1] ~= case[2] then
    local nudge = ""
    if text:find("==%s*yes%f[%W]") or text:find("==%s*no%f[%W]") then
      nudge = " (the value you compare with is text, so it needs quotes)"
    end
    return L.fail("main.lua prints the wrong line when signcolumn is " .. case[1] .. nudge)
  end
end
