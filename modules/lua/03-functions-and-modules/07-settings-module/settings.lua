-- The settings module: Neovim settings, with defaults you can override.
local M = {}

-- 1. M.defaults: the six settings from the settings table.


-- 2. M.merge(overrides): a new table with every default, and each
--    override's value in its place. Leave M.defaults unchanged.
-- 3. In merge, an override whose name isn't in M.defaults stops with
--    error("unknown setting: " .. name, 0).


return M
