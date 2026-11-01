-- Checks the pack-start lesson: a start package called hello sets
-- vim.g.hello to "loaded" by itself as Neovim starts. Either place for the
-- package passes: data/nvim/site/pack or config/nvim/pack (F23).
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")

if cfg.stopped(nc) then
  return nc.done()
end

-- A path with / between its parts: Windows names may use \.
local function slashed(p)
  return (p:gsub("\\", "/"))
end

-- The start-package plugin files Neovim ran, from the working copy's folders.
local function start_plugin_files()
  local out = {}
  for _, s in ipairs(vim.fn.getscriptinfo()) do
    local name = slashed(s.name)
    if name:find("/pack/[^/]+/start/[^/]+/plugin/") and not name:find("/share/nvim/runtime/", 1, true) then
      out[#out + 1] = s.name
    end
  end
  return out
end

-- Where the learner's hello.lua files are, to word the message only.
local function where()
  local work = os.getenv("WORK_DIR")
  local found = {}
  for _, p in ipairs(vim.fn.globpath(work, "**/*.lua", false, true)) do
    local rel = slashed(p:sub(#work + 2))
    if rel ~= "config/nvim/init.lua" and not rel:match("^state/") and not rel:match("^cache/") then
      found[#found + 1] = rel
    end
  end
  return found
end

-- Run the start plugins again with vim.g.hello cleared: the value must come
-- from a plugin, not from init.lua.
local files = start_plugin_files()
vim.g.hello = nil
for _, f in ipairs(files) do
  pcall(dofile, f)
end

if vim.g.hello == "loaded" then
  return nc.done()
end
local rels = where()
local msg
for _, rel in ipairs(rels) do
  if rel:find("/opt/", 1, true) then
    msg = "your plugin is under opt/, which waits for :packadd: a plugin that loads at start goes under start/"
  elseif rel:find("pack/[^/]+/start/plugin/") then
    msg = "start/ needs a folder for the plugin itself, named after it, with plugin/ inside that"
  elseif rel:find("/pack/", 1, true) and not rel:find("^data/nvim/site/pack/") and not rel:find("^config/nvim/pack/") then
    msg = "the pack folder is in the wrong place: it goes inside data/nvim/site"
  end
end
if msg then
  nc.fail(msg)
elseif #files > 0 then
  nc.fail("your plugin runs at start, but it doesn't set vim.g.hello to the text the task gives")
elseif cfg.init_code():find("hello", 1, true) then
  nc.fail("vim.g.hello has to be set by the plugin's own file, not by init.lua")
else
  nc.fail("no plugin ran at start yet: make the file at the path the task gives, then save it with :w ++p")
end
nc.done()
