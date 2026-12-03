-- Checks the vim-fn lesson: system names the system Neovim runs on, from
-- vim.fn.has compared with 1. main.lua runs three times, with has faked to
-- answer as Windows, macOS and Linux would, so the verdict is the same on
-- every computer.
local L = dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua")

-- Each case: the name system should hold, the has() feature it is known by,
-- and the system features has() answers 1 for.
local CASES = {
  { "Windows", "win32", { "win32", "win64" } },
  { "macOS", "mac", { "mac", "macunix", "osx", "osxdarwin", "unix", "bsd" } },
  { "Linux or other", "linux", { "linux", "unix" } },
}
local SYSTEM_FEATURES = {
  "win32", "win64", "win16", "win95", "mac", "macunix", "osx", "osxdarwin",
  "unix", "linux", "bsd", "sun", "hpux", "wsl",
}

-- One line put in front of the learner's first line, so line numbers in
-- error messages stay the learner's own. has() (and vim.call("has", …))
-- answers 1 or 0 for the system features, and Neovim's own answer for the
-- rest (versions and the like). The rest goes to the saved vim.call, not the
-- saved vim.fn.has: Neovim's vim.fn.has looks vim.call up when it runs, so
-- it would find the fake one and call itself for ever.
local function fake(yes)
  local on, sys = {}, {}
  for _, f in ipairs(yes) do
    on[f] = true
  end
  for _, f in ipairs(SYSTEM_FEATURES) do
    sys[f] = true
  end
  return ("local __on, __sys, __call = %s, %s, vim.call; "
    .. "vim.fn.has = function(f) if __sys[f] then return __on[f] and 1 or 0 end return __call('has', f) end; "
    .. "vim.call = function(n, ...) if n == 'has' then return vim.fn.has(...) end return __call(n, ...) end; ")
    :format(vim.inspect(on, { newline = "", indent = "" }), vim.inspect(sys, { newline = "", indent = "" }))
end

local text = L.read("main.lua") or ""
local uses_has = text:find("has%s*%(") ~= nil or text:find("[\"']has[\"']") ~= nil
local report = [[io.stdout:write("@@" .. vim.json.encode({ system = tostring(system) }) .. "\n")]]

for _, case in ipairs(CASES) do
  local want, feature = case[1], case[2]
  local got, lines, code, out = L.probe(fake(case[3]) .. text, report)
  if code ~= 0 then
    return L.fail("main.lua stopped with an error: " .. L.error_line(out, "main.lua"))
  end
  if not got then
    return L.fail("main.lua finished before its last line: take out any return at the top level")
  end
  if got.system == "nil" then
    return L.fail("system holds nothing yet")
  end
  if got.system ~= want then
    if not uses_has then
      return L.fail("system must come from vim.fn.has, so it changes with the system Neovim runs on")
    end
    if got.system == "Windows" or got.system == "macOS" then
      return L.fail("when Neovim has " .. feature .. ", system says " .. got.system
        .. ": has gives 0 for no, and 0 counts as true in Lua, so compare with 1")
    end
    return L.fail("when Neovim has " .. feature .. ", system isn't the right name: check each test and the spelling of each name")
  end
  if not L.same_lines(lines, { want }) then
    return L.fail("main.lua should print one line: system")
  end
end
