-- Checks the run-some-lua lesson: main.lua prints "Tabs are <width> columns wide",
-- worked out from width. Runs as nvim --clean -l, where print goes to
-- stderr, so fail lines are written to stdout with io.stdout:write.
local function fail(msg)
  io.stdout:write(vim.json.encode({ fail = msg }), "\n")
end

-- Runs a Lua file the way Run does, and returns what it printed (stderr)
-- and its exit code. NVIM_LOG_FILE keeps Neovim's log out of the home folder.
local function run(path, cwd)
  local r = vim.system({ "nvim", "--clean", "-l", path }, {
    cwd = cwd,
    env = { NVIM_LOG_FILE = "/dev/null" },
  }):wait()
  return r.stderr or "", r.code
end

local function has_line(text, want)
  for line in text:gmatch("[^\n]+") do
    if vim.trim(line) == want then
      return true
    end
  end
  return false
end

local work = os.getenv("WORK_DIR")
local printed, code = run("main.lua", work)
if code ~= 0 then
  fail("main.lua stopped with an error: " .. (printed:match("[^\r\n]*"):gsub("^E%d+: [%a ]-[Ll]ua chunk: ", "")))
elseif vim.trim(printed) == "" then
  fail("main.lua doesn't print anything yet: add a print(...) line below width")
elseif not has_line(printed, "Tabs are 4 columns wide") then
  fail("main.lua doesn't print the sentence yet: check the words and the spaces around width")
else
  -- The same file with another width must print the new number.
  local text = table.concat(vim.fn.readfile(work .. "/main.lua"), "\n")
  local changed, n = text:gsub("(local%s+width%s*=%s*)%d+", "%16", 1)
  if n == 0 then
    fail("keep the line local width = 4 at the top of main.lua")
  else
    local copy = vim.fn.tempname() .. ".lua"
    vim.fn.writefile(vim.split(changed, "\n"), copy)
    if not has_line(run(copy, work), "Tabs are 6 columns wide") then
      fail("join width into the sentence with .., don't type the number in")
    end
  end
end
