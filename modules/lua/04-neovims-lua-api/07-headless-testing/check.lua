-- Checks the headless-testing lesson: main.lua's asserts pass on the given
-- config and stop, with the learner's own message, on four broken ones.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

local GOOD = {
  "-- A small config, ready made.",
  "vim.o.tabstop = 4",
  "vim.o.shiftwidth = 4",
  "vim.o.expandtab = true",
}
local main = L.read("main.lua") or ""

-- Runs main.lua beside a config.lua holding lines.
local function run_with(lines)
  local _, dir = L.copy(main, {}, "main.lua")
  vim.fn.writefile(lines, dir .. "/config.lua")
  return L.run(dir .. "/main.lua", dir)
end

local lines, code, out = run_with(GOOD)
if code ~= 0 then
  return L.fail("with the config as given, main.lua stops: " .. L.error_line(out, "main.lua"))
end
if not L.has_line(lines, "config ok") then
  return L.fail("with the config as given, main.lua doesn't print config ok yet")
end
-- Each broken config: what is wrong, then the lines of GOOD it replaces.
-- tabstop and shiftwidth both 8 still pass the shiftwidth test, so only
-- the tabstop assert catches it.
local broken = {
  { "tabstop is 8", { [2] = "vim.o.tabstop = 8" } },
  { "tabstop and shiftwidth are both 8", { [2] = "vim.o.tabstop = 8", [3] = "vim.o.shiftwidth = 8" } },
  { "expandtab is off", { [4] = "vim.o.expandtab = false" } },
  { "shiftwidth is 2", { [3] = "vim.o.shiftwidth = 2" } },
}
for _, b in ipairs(broken) do
  local cfg = vim.deepcopy(GOOD)
  for i, line in pairs(b[2]) do
    cfg[i] = line
  end
  local blines, bcode, bout = run_with(cfg)
  if bcode == 0 then
    return L.fail("when " .. b[1] .. ", main.lua still runs to the end: add an assert that catches it")
  end
  if bout:find("assertion failed!", 1, true) then
    return L.fail("when " .. b[1] .. ", the assert stops main.lua without a message of its own: give each assert a message")
  end
  if L.has_line(blines, "config ok") then
    return L.fail("main.lua prints config ok before its asserts: print it last")
  end
end
