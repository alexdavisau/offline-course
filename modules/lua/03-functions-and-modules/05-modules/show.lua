-- A module of helpers for showing settings.
local M = {}

function M.line(name, value)
  return name .. " = " .. tostring(value)
end

return M
