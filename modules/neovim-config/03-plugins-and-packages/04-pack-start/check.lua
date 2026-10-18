-- Checks the pack-start lesson: a start package hello sets vim.g.hello.
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local hints = dofile(os.getenv("MODULE_DIR") .. "/_lib/hints.lua")

local err = nc.start_error()
if err then
  nc.fail(hints.start_message(err))
  return nc.done()
end

if vim.g.hello ~= "loaded" then
  -- Look for the learner's hello.lua (reading only) to say what's wrong.
  local work = os.getenv("WORK_DIR")
  local found = vim.fn.globpath(work, "**/hello.lua", false, true)
  local rel = found[1] and found[1]:sub(#work + 2) or nil
  if vim.g.hello ~= nil then
    nc.fail("hello ran, but vim.g.hello isn't the text the task gives: check the spelling and the quotes")
  elseif rel == nil then
    nc.fail("there's no hello.lua in the working folder yet: open it with :e and its path, then save with :w ++p")
  elseif rel:find("/opt/", 1, true) then
    nc.fail("hello.lua is under opt/, which waits for :packadd: a plugin under start/ loads by itself")
  elseif rel:find("/start/plugin/", 1, true) then
    nc.fail("start/ holds one folder per plugin: put the plugin's own folder, hello, between start/ and plugin/")
  elseif not (rel:find("^data/nvim/site/pack/") or rel:find("^config/nvim/pack/")) then
    nc.fail("hello.lua isn't where Neovim looks for packages: pack/ goes inside data/nvim/site")
  elseif not rel:find("/plugin/hello%.lua$") then
    nc.fail("hello.lua must sit in the plugin's plugin/ folder to run by itself at start")
  else
    local dir = found[1]:gsub("/plugin/hello%.lua$", "")
    local on_path = false
    for _, p in ipairs(vim.api.nvim_list_runtime_paths()) do
      if vim.fs.normalize(p) == vim.fs.normalize(dir) then on_path = true end
    end
    if on_path then
      nc.fail("hello.lua ran, but vim.g.hello is still empty: text needs quotes")
    else
      nc.fail("hello.lua is in a pack folder but didn't run at start: check each folder name in its path")
    end
  end
end
nc.done()
