-- Checks the pack-start lesson: a plugin under pack/<group>/start/<plugin>/
-- ran at start and set vim.g.hello to "loaded".
local nc = dofile(os.getenv("MODULE_DIR") .. "/_lib/nvimcheck.lua")
local cfg = dofile(os.getenv("MODULE_DIR") .. "/_lib/cfg.lua")

if cfg.stop_on_start_error(nc) then
  return
end

-- Run each start-plugin file again with vim.g.hello cleared: the value must
-- come from one of them.
local was = vim.g.hello
local from_plugin = false
for _, path in ipairs(cfg.scripts_matching("/pack/[^/]+/start/[^/]+/plugin/[^/]+$")) do
  vim.g.hello = nil
  pcall(vim.cmd.source, vim.fn.fnameescape(path))
  if vim.g.hello == "loaded" then
    from_plugin = true
    break
  end
end

if not from_plugin then
  local work = os.getenv("WORK_DIR")
  -- True when a path matching the pattern exists, under either folder that
  -- can hold packages (or under the working copy, with base = "").
  local function any(pattern, base)
    for _, b in ipairs(base and { base } or { "data/nvim/site/", "config/nvim/" }) do
      if #vim.fn.glob(work .. "/" .. b .. pattern, false, true) > 0 then
        return true
      end
    end
    return false
  end
  if any("pack/*/opt/*") then
    nc.fail("your plugin is under opt, which waits for :packadd: put it under start instead")
  elseif any("pack/*/start/plugin") then
    nc.fail("the plugin needs its own folder inside start, with plugin/ inside that")
  elseif any("data/nvim/pack", "") or any("data/pack", "") then
    nc.fail("packages in the data folder go inside its site folder: data/nvim/site/pack/…")
  elseif was == "loaded" then
    nc.fail("vim.g.hello is set, but not by a plugin: put the line in the plugin's own file, not in init.lua")
  elseif #cfg.scripts_matching("/pack/[^/]+/start/[^/]+/plugin/[^/]+$") > 0 then
    nc.fail("your plugin runs at start, but doesn't set vim.g.hello to the text the task gives")
  else
    nc.fail("no plugin under pack/…/start ran at start yet: check the path, folder by folder")
  end
end
nc.done()
