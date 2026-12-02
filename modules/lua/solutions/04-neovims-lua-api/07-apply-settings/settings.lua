-- The settings module: Neovim settings, with defaults you can override.
local M = {}

-- 1. M.defaults: the six settings from the settings table.
M.defaults = {
  number = true,
  relativenumber = true,
  tabstop = 4,
  shiftwidth = 4,
  expandtab = true,
  signcolumn = "yes",
}

-- 2. M.merge(overrides): a new table with every default, and each
--    override's value in its place. Leave M.defaults unchanged.
-- 3. In merge, an override whose name isn't in M.defaults stops with
--    error("unknown setting: " .. name, 0).
function M.merge(overrides)
  local result = {}
  for name, value in pairs(M.defaults) do
    result[name] = value
  end
  for name, value in pairs(overrides) do
    if M.defaults[name] == nil then
      error("unknown setting: " .. name, 0)
    end
    result[name] = value
  end
  return result
end

-- 4. M.apply(overrides): merge, set every merged setting as a Neovim option
--    with vim.o, and return the merged table.
function M.apply(overrides)
  local merged = M.merge(overrides)
  for name, value in pairs(merged) do
    vim.o[name] = value
  end
  return merged
end

return M
