local system

-- Store "Windows", "macOS" or "Linux or other" in system, then print it:
if vim.fn.has("win32") == 1 then
  system = "Windows"
elseif vim.fn.has("mac") == 1 then
  system = "macOS"
else
  system = "Linux or other"
end
print(system)
