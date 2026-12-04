-- luacheck: helpers for the check.lua scripts of the Lua module.
-- A check runs as nvim --clean -l, so its own print goes to stderr; fail
-- lines are written to stdout with io.stdout:write, through vim.json.encode,
-- so any message is safely escaped.
-- Load it with dofile(os.getenv("MODULE_DIR") .. "/_lib/luacheck.lua").
local M = {}

M.work = os.getenv("WORK_DIR")

-- One problem for the learner.
function M.fail(msg)
  io.stdout:write(vim.json.encode({ fail = msg }), "\n")
end

-- A file of the working copy as one string, or nil when it's missing.
function M.read(rel)
  local path = M.work .. "/" .. rel
  if vim.fn.filereadable(path) == 0 then
    return nil
  end
  return table.concat(vim.fn.readfile(path), "\n")
end

-- Neovim's first error line, without its "E5113: Lua chunk:" lead-in and
-- with any folder in front of the file name taken off, so a temporary
-- copy reads as the learner's own file (name).
function M.error_line(text, name)
  local first
  for line in text:gmatch("[^\n]+") do
    if line:match("^E%d+:") then
      first = line
      break
    end
  end
  first = first or text:match("[^\n]*")
  -- A message that ends in ":" (require's "error loading module ...:")
  -- carries its reason on the next, indented line.
  if first:match(":%s*$") then
    local after = text:match(vim.pesc(first) .. "\n%s*([^\n]+)")
    if after then
      first = first .. " " .. after
    end
  end
  first = first:gsub("^E%d+: [%a ]-[Ll]ua chunk: ", "")
  first = first:gsub("^E0: ", "")
  -- A copy's path may hold spaces (a Windows user name): drop all of it.
  first = first:gsub("^.-[/\\]lesson%-copy%.lua:", "lesson-copy.lua:")
  first = first:gsub("[^%s]-([^/\\%s]+%.lua:%d+:)", "%1")
  if name then
    first = first:gsub("^lesson%-copy%.lua:", name .. ":")
  end
  return first
end

-- The results of runs stopped at their deadline, by folder and file text
-- (see run): a probe with code added is another file, run on its own.
local timed_out = {}

local function run_key(path, cwd)
  local f = io.open(path, "rb")
  local text = f and f:read("*a") or ""
  if f then
    f:close()
  end
  return (cwd or M.work or "") .. "\0" .. path .. "\0" .. text
end

-- Runs a Lua file the way Run does (nvim --clean -l), in the folder cwd
-- (the working copy by default). Returns a list of the lines it printed,
-- the exit code, and the raw text. print writes to stderr under -l; stdout
-- is read too, in case a Neovim version writes it there.
-- Once a run is stopped at the 4-second deadline (exit code 124), a later
-- run of the same file text in the same folder gives that result at once instead of
-- waiting again: a loop that never ends would otherwise run into the
-- check's own timeout, and the learner would see "the check took longer
-- than 10 s" instead of the message below.
function M.run(path, cwd)
  local key = run_key(path, cwd)
  if timed_out[key] then
    return unpack(timed_out[key])
  end
  local r = vim.system({ vim.v.progpath, "--clean", "-l", path }, {
    cwd = cwd or M.work,
    text = true,
  }):wait(4000)
  local text = ((r.stdout or "") .. (r.stderr or "")):gsub("\r", "")
  -- Killed at the deadline (124) or by a signal: say so, in error_line's form.
  if r.code == 124 or (r.signal or 0) ~= 0 then
    text = "E0: it didn't finish within 4 seconds: is there a loop that never ends?\n" .. text
    if r.code == 0 then
      r.code = 124
    end
  end
  local lines = {}
  for line in text:gmatch("[^\n]+") do
    -- A probe's own line (see probe) is never the learner's output.
    if not line:find("^@@") then
      lines[#lines + 1] = vim.trim(line)
    end
  end
  local stdout = (r.stdout or ""):gsub("\r", "")
  if r.code == 124 then
    timed_out[key] = { lines, r.code, text, stdout }
  end
  return lines, r.code, text, stdout
end

-- Runs text with code added at its end, where the file's own local
-- variables are still in reach, from a copy in a new folder holding the
-- files listed in others too. The code reports by writing one line to
-- stdout: io.stdout:write("@@" .. vim.json.encode(value) .. "\n").
-- Returns that value (nil when no line came), the lines the program
-- printed, the exit code and the raw text.
function M.probe(text, code, others, name)
  -- A syntax error is reported from the learner's text alone, so its line
  -- number and wording never point at the code added here.
  local ok, err = loadstring(text, "=" .. (name or "main.lua"))
  if not ok then
    return nil, {}, 1, "E5112: Lua chunk: " .. tostring(err)
  end
  -- The learner's file loads but the joined copy doesn't: the file ends in
  -- a top-level return, and nothing may follow a return in Lua.
  local joined = text .. "\n" .. code .. "\n"
  if not loadstring(joined, "=copy") then
    return nil, {}, 1,
      "nothing may come after a return at the top level, so the check can't add its test after the last line: take that return out"
  end
  local path, dir = M.copy(joined, others)
  local lines, rc, out, stdout = M.run(path, dir)
  local found = stdout:match("@@([^\n]*)")
  local value
  if found then
    local ok, decoded = pcall(vim.json.decode, found)
    value = ok and decoded or nil
  end
  return value, lines, rc, out
end

-- Writes text to a new folder outside the working copy as name (default
-- "lesson-copy.lua"), with copies of the other files listed in others, and
-- returns the file's path and the folder. Used to run the learner's code
-- with other values.
function M.copy(text, others, name)
  local dir = vim.fn.tempname()
  vim.fn.mkdir(dir, "p")
  for _, rel in ipairs(others or {}) do
    local body = M.read(rel)
    if body then
      vim.fn.writefile(vim.split(body, "\n", { plain = true }), dir .. "/" .. rel)
    end
  end
  local path = dir .. "/" .. (name or "lesson-copy.lua")
  vim.fn.writefile(vim.split(text, "\n", { plain = true }), path)
  return path, dir
end

-- Replaces the value on the first line "local <name> = <value>" in text.
-- Returns the new text, or nil when there is no such line.
function M.set_local(text, name, value)
  local s, e = text:find("local%s+" .. name .. "%s*=%s*")
  if not s then
    -- "local name" with no value holds nil: give it one.
    s, e = text:find("local%s+" .. name .. "%f[^%w_]")
    if not s then
      return nil
    end
    return text:sub(1, e) .. " = " .. value .. text:sub(e + 1)
  end
  local stop
  if text:sub(e + 1, e + 1) == "{" then
    -- A table may run over several lines: replace up to its matching }.
    local depth = 0
    for i = e + 1, #text do
      local c = text:sub(i, i)
      if c == "{" then
        depth = depth + 1
      elseif c == "}" then
        depth = depth - 1
        if depth == 0 then
          stop = i
          break
        end
      end
    end
    if not stop then
      return nil
    end
  else
    -- The value ends at the line's end, or at the first ; or -- comment
    -- outside a quoted string, whichever comes first.
    local line_end = (text:find("\n", e + 1, true) or (#text + 1)) - 1
    stop = line_end
    local quote
    local i = e + 1
    while i <= line_end do
      local c = text:sub(i, i)
      if quote then
        if c == "\\" then
          i = i + 1
        elseif c == quote then
          quote = nil
        end
      elseif c == '"' or c == "'" then
        quote = c
      elseif c == ";" or text:sub(i, i + 1) == "--" then
        stop = i - 1
        break
      end
      i = i + 1
    end
    -- Keep the space before a ; or comment.
    while stop > e and text:sub(stop, stop):match("%s") do
      stop = stop - 1
    end
  end
  return text:sub(1, e) .. value .. text:sub(stop + 1)
end

-- True when the list of lines holds want exactly (spaces at the ends ignored).
function M.has_line(lines, want)
  for _, line in ipairs(lines) do
    if line == want then
      return true
    end
  end
  return false
end

-- True when the list of lines is exactly want, line for line.
function M.same_lines(lines, want)
  if #lines ~= #want then
    return false
  end
  for i = 1, #want do
    if lines[i] ~= want[i] then
      return false
    end
  end
  return true
end

return M
