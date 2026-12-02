local filetypes = { "lua", "python" }

-- Add "sql" to the end, then print how many there are:
filetypes[#filetypes + 1] = "sql"
print(#filetypes)
