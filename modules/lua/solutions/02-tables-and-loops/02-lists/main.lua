local filetypes = { "lua", "python", "markdown" }

-- Print the second, replace the third with "sql", then print the third:
print(filetypes[2])
filetypes[3] = "sql"
print(filetypes[3])
