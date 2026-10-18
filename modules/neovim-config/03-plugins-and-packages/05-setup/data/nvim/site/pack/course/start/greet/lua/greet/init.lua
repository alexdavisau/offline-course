-- greet: a tiny plugin written for this course. It says hello.
local M = {}

M.config = { name = "friend", greeting = "Hello" }
M.did_setup = false

function M.setup(opts)
  if opts ~= nil and type(opts) ~= "table" then
    error('greet.setup needs a table, like { name = "Ana" }', 2)
  end
  M.config = vim.tbl_extend("force", M.config, opts or {})
  M.did_setup = true
end

function M.message()
  return M.config.greeting .. ", " .. M.config.name .. "!"
end

function M.hello()
  vim.g.greet_last = M.message()
  vim.api.nvim_echo({ { M.message() } }, false, {})
end

return M
