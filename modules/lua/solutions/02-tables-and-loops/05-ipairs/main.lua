local plugins = { "greet", "clock", "notes" }

-- Print one line per plugin, such as plugin 1 of 3: greet
for i, plugin in ipairs(plugins) do
  print("plugin " .. i .. " of " .. #plugins .. ": " .. plugin)
end
