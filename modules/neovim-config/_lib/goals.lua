-- goals: the behaviour tests shared by this module's projects.
-- Load it with dofile(os.getenv("MODULE_DIR") .. "/_lib/goals.lua").
-- Each function takes nvimcheck (nc) and returns a list of fail messages,
-- empty when the goal is met. They press keys and read files back from
-- scratch files outside the working copy; they never write into it.
local M = {}

-- Chapter 1's options: numbers, 4-space tabs and indents, sign column.
function M.chapter1(nc)
  local f = {}
  if vim.o.number ~= true then table.insert(f, "line numbers are off: keep number on") end
  if vim.o.relativenumber ~= true then table.insert(f, "relative numbers are off at start: keep relativenumber on") end
  if vim.fn.strdisplaywidth("\t") ~= 4 then table.insert(f, "a tab isn't 4 columns wide: keep tabstop") end
  nc.scratch({ "x" })
  pcall(nc.press, "0>>")
  if vim.api.nvim_get_current_line() ~= "    x" then
    table.insert(f, "an indent (>>) isn't 4 spaces: keep shiftwidth and expandtab")
  end
  if vim.o.signcolumn ~= "yes" then table.insert(f, "the sign column isn't always shown: keep signcolumn, in quotes") end
  return f
end

-- The leader is Space.
function M.leader()
  if vim.g.mapleader == " " then return {} end
  if vim.g.mapleader == "<Space>" or vim.g.mapleader == "<space>" then
    return { "the leader is the text <Space>, not the key: write the key itself between the quotes" }
  end
  return { "Space isn't the leader: set vim.g.mapleader to the key itself, in quotes" }
end

-- A message for a <leader> mapping that didn't work, naming the leader order
-- when the mapping exists with the old leader \ instead.
local function leader_trouble(key, what)
  if vim.fn.maparg("\\" .. key, "n") ~= "" then
    return "your <leader>" .. key .. " mapping was made before the leader was set, so it uses \\ instead: set vim.g.mapleader above the mappings"
  end
  return "pressing Space then " .. key .. " doesn't " .. what .. " yet: map <leader>" .. key .. " in Normal mode, below the leader line"
end

-- Space then w saves a changed file.
function M.leader_saves(nc)
  local path = nc.scratch({ "before" })
  vim.api.nvim_buf_set_lines(0, 0, -1, false, { "after" })
  pcall(nc.press, "<Space>w")
  if vim.fn.readfile(path)[1] ~= "after" then
    return { leader_trouble("w", "save the file") }
  end
  return {}
end

-- Space then n switches relative numbers.
function M.leader_relnum(nc)
  nc.scratch({ "one", "two" })
  local before = vim.o.relativenumber
  pcall(nc.press, "<Space>n")
  if vim.o.relativenumber == before then
    return { leader_trouble("n", "switch relative numbers") }
  end
  return {}
end

-- jk leaves Insert mode: after ihellojkx the line is "hell".
function M.jk(nc)
  nc.scratch({ "" })
  pcall(nc.press, "ihellojkx")
  local line = vim.api.nvim_get_current_line()
  if line == "hell" then return {} end
  if line == "hellojkx" then
    return { "typing jk while in Insert mode still types jk: map jk for Insert mode" }
  end
  return { "typing jk in Insert mode doesn't leave Insert mode: the action is the Escape key, in angle brackets" }
end

-- Trailing spaces are gone from the file on disk after a write.
function M.trim(nc)
  local path = nc.scratch({ "one  ", "two\t", "three" })
  local ok = pcall(vim.cmd.write)
  local want = { "one", "two", "three" }
  if not ok then
    return { "writing a file with :write failed once your config had loaded: check what your autocommand runs" }
  end
  if vim.deep_equal(vim.fn.readfile(path), want) then return {} end
  if vim.deep_equal(vim.api.nvim_buf_get_lines(0, 0, -1, false), want) then
    return { "the file on disk still has its trailing spaces: trim them on the event just before a write" }
  end
  return { "trailing spaces aren't trimmed when a file is written: run trim_spaces from an autocommand before each write" }
end

return M
