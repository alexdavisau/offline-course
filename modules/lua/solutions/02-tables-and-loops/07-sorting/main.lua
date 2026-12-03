local plugins = { "notes", "tree", "clock", "greet" }

-- Sort plugins, then print the first name and the last:
table.sort(plugins)
print(plugins[1])
print(plugins[#plugins])
